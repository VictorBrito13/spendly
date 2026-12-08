use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use spendly_backend::features::investments::adapters::import_writer::InvestmentImportWriter;
use spendly_backend::features::transactions::adapters::import_writer::TransactionImportWriter;
use spendly_backend::features::{
    auth, capture, catalogs, companion, dashboards, goals, imports, investments, prices,
    transactions,
};
use spendly_backend::shared::{
    config::Config, db, jobs, rate_limit::RateLimiter, router, state::AppState,
};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    init_tracing();

    let config = Config::from_env()?;

    let pool = db::connect(&config.database_url).await?;
    db::run_migrations(&pool).await?;

    let auth = auth::build(&config, pool.clone());
    let catalogs = catalogs::build(pool.clone());
    let transactions = transactions::build(pool.clone());
    let investments = investments::build(pool.clone());
    let prices = prices::build(pool.clone(), &config);
    let portfolio = investments::build_portfolio_reader(investments.clone(), pool.clone());
    let dashboards = dashboards::build(pool.clone(), portfolio);
    let goals = goals::build(pool.clone());
    let capture = capture::build(pool.clone(), transactions.clone(), &config);
    let companion = companion::build(pool.clone(), goals.clone(), dashboards.clone(), &config);
    let transaction_writer = Arc::new(TransactionImportWriter::new(transactions.clone()));
    let investment_writer = Arc::new(InvestmentImportWriter::new(investments.clone()));
    let imports = imports::build(pool.clone(), transaction_writer, investment_writer, &config);
    auth.bootstrap_admin(
        config.bootstrap_admin_email.as_deref(),
        config.bootstrap_admin_password.as_deref(),
    )
    .await?;

    jobs::spawn_prices(prices.clone(), &config);

    let state = AppState {
        pool,
        auth,
        catalogs,
        transactions,
        investments,
        prices,
        dashboards,
        goals,
        capture,
        companion,
        imports,
        cookie_secure: config.cookie_secure(),
        rate_limiter: Arc::new(RateLimiter::new(20, Duration::from_secs(60))),
    };
    jobs::spawn(state.clone());

    let app = router::build(state);
    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    let listener = tokio::net::TcpListener::bind(addr).await?;

    tracing::info!(%addr, environment = %config.environment, "spendly backend listening");

    axum::serve(listener, app).await?;

    Ok(())
}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    tracing_subscriber::fmt().with_env_filter(filter).init();
}
