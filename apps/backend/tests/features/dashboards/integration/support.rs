use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde_json::Value;
use sqlx::MySqlPool;
use tower::ServiceExt;
use uuid::Uuid;

use spendly_backend::features::auth::adapters::persistence::{
    MySqlRefreshTokenRepository, MySqlUserRepository,
};
use spendly_backend::features::auth::adapters::security::{
    Argon2Hasher, JwtIssuer, Sha256TokenGenerator, SystemClock as AuthSystemClock,
};
use spendly_backend::features::auth::application::AuthService;
use spendly_backend::features::dashboards::application::{Clock, DashboardsService};
use spendly_backend::features::dashboards::build_with_clock;
use spendly_backend::features::investments::adapters::import_writer::InvestmentImportWriter;
use spendly_backend::features::prices::adapters::{
    MySqlPriceRepository, SystemClock as PricesClock,
};
use spendly_backend::features::prices::application::PricesService;
use spendly_backend::features::transactions::adapters::import_writer::TransactionImportWriter;
use spendly_backend::features::{catalogs, imports, investments, transactions};
use spendly_backend::shared::application::ports::portfolio_reader::{
    MonthInvestment, PortfolioReader, PortfolioReaderError, PortfolioSnapshot,
};
use spendly_backend::shared::domain::money::{Currency, Money};
use spendly_backend::shared::rate_limit::RateLimiter;
use spendly_backend::shared::state::AppState;

pub const PASSWORD: &str = "correct-horse-battery";

pub struct FixedClock {
    pub today: NaiveDate,
}

impl Clock for FixedClock {
    fn today(&self) -> NaiveDate {
        self.today
    }
}

pub fn fixed_clock(today: &str) -> Arc<dyn Clock> {
    Arc::new(FixedClock {
        today: today.parse().unwrap(),
    })
}

pub struct FakePortfolioReader {
    snapshot: Mutex<PortfolioSnapshot>,
    contributions: Mutex<Vec<MonthInvestment>>,
    volatile: Mutex<Money>,
    fees: Mutex<Money>,
}

impl Default for FakePortfolioReader {
    fn default() -> Self {
        Self {
            snapshot: Mutex::new(PortfolioSnapshot {
                total_value_mxn: Decimal::ZERO,
                liquid_value_mxn: Decimal::ZERO,
                volatile_value_mxn: Decimal::ZERO,
                net_invested_mxn: Decimal::ZERO,
                realized_pnl_mxn: Decimal::ZERO,
                unrealized_pnl_mxn: Decimal::ZERO,
                return_pct: None,
                fees_usd_total: Decimal::ZERO,
                fees_mxn_total: Decimal::ZERO,
                priced_at: None,
                stale_prices: Vec::new(),
                unpriced_assets: Vec::new(),
            }),
            contributions: Mutex::new(Vec::new()),
            volatile: Mutex::new(Money::zero(Currency::Mxn)),
            fees: Mutex::new(Money::zero(Currency::Mxn)),
        }
    }
}

impl FakePortfolioReader {
    pub fn set_snapshot(&self, snapshot: PortfolioSnapshot) {
        *self.snapshot.lock().unwrap() = snapshot;
    }

    pub fn set_snapshot_values(&self, total: &str, liquid: &str, volatile: &str) {
        let mut snapshot = self.snapshot.lock().unwrap();
        snapshot.total_value_mxn = total.parse().unwrap();
        snapshot.liquid_value_mxn = liquid.parse().unwrap();
        snapshot.volatile_value_mxn = volatile.parse().unwrap();
    }

    pub fn set_contribution(&self, month: &str, amount: &str) {
        let month: NaiveDate = format!("{month}-01").parse().unwrap();
        let amount: Decimal = amount.parse().unwrap();
        self.contributions.lock().unwrap().push(MonthInvestment {
            month,
            contributed: Money::new(amount, Currency::Mxn),
        });
    }

    pub fn set_volatile(&self, amount: &str) {
        let amount: Decimal = amount.parse().unwrap();
        *self.volatile.lock().unwrap() = Money::new(amount, Currency::Mxn);
    }

    pub fn set_fees(&self, amount: &str) {
        let amount: Decimal = amount.parse().unwrap();
        *self.fees.lock().unwrap() = Money::new(amount, Currency::Mxn);
    }
}

#[async_trait]
impl PortfolioReader for FakePortfolioReader {
    async fn snapshot(
        &self,
        _owner_id: Uuid,
        _as_of: NaiveDate,
    ) -> Result<PortfolioSnapshot, PortfolioReaderError> {
        Ok(self.snapshot.lock().unwrap().clone())
    }

    async fn net_invested_by_month(
        &self,
        _owner_id: Uuid,
        _from: NaiveDate,
        _to: NaiveDate,
    ) -> Result<Vec<MonthInvestment>, PortfolioReaderError> {
        Ok(self.contributions.lock().unwrap().clone())
    }

    async fn net_invested_volatile(
        &self,
        _owner_id: Uuid,
        _from: NaiveDate,
        _to: NaiveDate,
    ) -> Result<Money, PortfolioReaderError> {
        Ok(self.volatile.lock().unwrap().clone())
    }

    async fn fees_paid(
        &self,
        _owner_id: Uuid,
        _from: NaiveDate,
        _to: NaiveDate,
    ) -> Result<Money, PortfolioReaderError> {
        Ok(self.fees.lock().unwrap().clone())
    }
}

fn auth_service(pool: &MySqlPool) -> AuthService {
    AuthService::new(
        Arc::new(MySqlUserRepository::new(pool.clone())),
        Arc::new(MySqlRefreshTokenRepository::new(pool.clone())),
        Arc::new(Argon2Hasher),
        Arc::new(JwtIssuer::new("test-secret", 900)),
        Arc::new(Sha256TokenGenerator),
        Arc::new(AuthSystemClock),
        900,
        604_800,
    )
}

pub fn build_service(
    pool: &MySqlPool,
    portfolio: Arc<FakePortfolioReader>,
    clock: Arc<dyn Clock>,
) -> Arc<DashboardsService> {
    build_with_clock(pool.clone(), portfolio, clock)
}

pub fn build_app(pool: &MySqlPool, service: Arc<DashboardsService>) -> (Router, AppState) {
    let prices = Arc::new(PricesService::new(
        Arc::new(MySqlPriceRepository::new(pool.clone())),
        Vec::new(),
        Vec::new(),
        Arc::new(PricesClock),
        0,
    ));
    let transactions = transactions::build(pool.clone());
    let investments = investments::build(pool.clone());
    let imports = imports::build_minimal(
        pool.clone(),
        Arc::new(TransactionImportWriter::new(transactions.clone())),
        Arc::new(InvestmentImportWriter::new(investments.clone())),
    );
    let state = AppState {
        goals: spendly_backend::features::goals::build(pool.clone()),
        capture: spendly_backend::features::capture::build_unconfigured(pool.clone()),
        companion: spendly_backend::features::companion::build_unconfigured(pool.clone()),
        pool: pool.clone(),
        auth: Arc::new(auth_service(pool)),
        catalogs: catalogs::build(pool.clone()),
        transactions,
        investments,
        prices,
        dashboards: service.clone(),
        imports,
        cookie_secure: false,
        rate_limiter: Arc::new(RateLimiter::new(1000, Duration::from_secs(60))),
    };
    let app = Router::new()
        .nest(
            "/api/v1",
            spendly_backend::features::dashboards::adapters::http::router(service),
        )
        .with_state(state.clone());
    (app, state)
}

pub async fn register(state: &AppState, email: &str) -> (String, Uuid) {
    let user = state.auth.register(email, PASSWORD).await.unwrap();
    let session = state.auth.login(email, PASSWORD).await.unwrap();
    (session.access.token, user.id)
}

pub async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    let body = match body {
        Some(body) => {
            builder = builder.header("content-type", "application/json");
            Body::from(body.to_string())
        }
        None => Body::empty(),
    };

    let response = app
        .clone()
        .oneshot(builder.body(body).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap()
    };

    (status, body)
}

pub async fn category_id(pool: &MySqlPool, name: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM categories WHERE name = ?")
        .bind(name)
        .fetch_one(pool)
        .await
        .unwrap()
}

pub async fn custodian_id(pool: &MySqlPool, name: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM custodians WHERE name = ?")
        .bind(name)
        .fetch_one(pool)
        .await
        .unwrap()
}

pub async fn create_category(pool: &MySqlPool, name: &str, real_spending: bool) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO categories (id, name, counts_as_real_spending) VALUES (?, ?, ?)")
        .bind(id)
        .bind(name)
        .bind(real_spending)
        .execute(pool)
        .await
        .unwrap();
    id
}

#[allow(clippy::too_many_arguments)]
pub async fn seed_transaction(
    pool: &MySqlPool,
    owner_id: Uuid,
    date: &str,
    transaction_type: &str,
    amount: &str,
    category_id: Option<Uuid>,
    note: Option<&str>,
    custodian_id: Option<Uuid>,
    custodian_to_id: Option<Uuid>,
    status: &str,
) {
    let amount: Decimal = amount.parse().unwrap();
    sqlx::query(
        r#"
        INSERT INTO transactions (
            id, owner_id, date, type, amount, currency, category_id, note,
            custodian_id, custodian_to_id, source, status
        ) VALUES (?, ?, ?, ?, ?, 'MXN', ?, ?, ?, ?, 'manual', ?)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(owner_id)
    .bind(date)
    .bind(transaction_type)
    .bind(amount)
    .bind(category_id)
    .bind(note)
    .bind(custodian_id)
    .bind(custodian_to_id)
    .bind(status)
    .execute(pool)
    .await
    .unwrap();
}

pub async fn count_params_rows(pool: &MySqlPool, owner_id: Uuid) -> i64 {
    sqlx::query_scalar("SELECT CAST(COUNT(*) AS SIGNED) FROM forecast_params WHERE owner_id = ?")
        .bind(owner_id)
        .fetch_one(pool)
        .await
        .unwrap()
}
