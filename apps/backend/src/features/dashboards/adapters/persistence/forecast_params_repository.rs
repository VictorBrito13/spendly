use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::features::dashboards::application::{ForecastParamsRepository, StoredForecastParams};
use crate::features::dashboards::domain::{DashboardsError, ForecastParams};
use crate::shared::domain::money::{Currency, Money};

pub struct MySqlForecastParamsRepository {
    pool: MySqlPool,
}

impl MySqlForecastParamsRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

fn map_db_error(error: sqlx::Error) -> DashboardsError {
    tracing::error!(error = %error, "forecast params query failed");
    DashboardsError::Internal
}

struct ForecastParamsRow {
    planned_monthly_savings: Decimal,
    conservative_haircut: Decimal,
    annual_change_volatiles: Decimal,
    annual_yield_stables: Decimal,
    updated_at: DateTime<Utc>,
}

impl From<ForecastParamsRow> for StoredForecastParams {
    fn from(row: ForecastParamsRow) -> Self {
        Self {
            params: ForecastParams {
                planned_monthly_savings: Money::new(row.planned_monthly_savings, Currency::Mxn),
                conservative_haircut: row.conservative_haircut,
                annual_change_volatiles: row.annual_change_volatiles,
                annual_yield_stables: row.annual_yield_stables,
            },
            updated_at: row.updated_at,
        }
    }
}

#[async_trait]
impl ForecastParamsRepository for MySqlForecastParamsRepository {
    async fn find_by_owner(
        &self,
        owner_id: Uuid,
    ) -> Result<Option<StoredForecastParams>, DashboardsError> {
        let row = sqlx::query!(
            r#"
            select planned_monthly_savings as `planned_monthly_savings: Decimal`,
                   conservative_haircut as `conservative_haircut: Decimal`,
                   annual_change_volatiles as `annual_change_volatiles: Decimal`,
                   annual_yield_stables as `annual_yield_stables: Decimal`,
                   updated_at as `updated_at: DateTime<Utc>`
            from forecast_params
            where owner_id = ?
            "#,
            owner_id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(map_db_error)?;

        Ok(row.map(|row| {
            StoredForecastParams::from(ForecastParamsRow {
                planned_monthly_savings: row.planned_monthly_savings,
                conservative_haircut: row.conservative_haircut,
                annual_change_volatiles: row.annual_change_volatiles,
                annual_yield_stables: row.annual_yield_stables,
                updated_at: row.updated_at,
            })
        }))
    }

    async fn upsert(
        &self,
        owner_id: Uuid,
        params: &ForecastParams,
    ) -> Result<StoredForecastParams, DashboardsError> {
        sqlx::query!(
            r#"
            insert into forecast_params (
                id,
                owner_id,
                planned_monthly_savings,
                conservative_haircut,
                annual_change_volatiles,
                annual_yield_stables
            )
            values (?, ?, ?, ?, ?, ?)
            on duplicate key update
                planned_monthly_savings = values(planned_monthly_savings),
                conservative_haircut = values(conservative_haircut),
                annual_change_volatiles = values(annual_change_volatiles),
                annual_yield_stables = values(annual_yield_stables)
            "#,
            Uuid::new_v4(),
            owner_id,
            params.planned_monthly_savings.amount,
            params.conservative_haircut,
            params.annual_change_volatiles,
            params.annual_yield_stables
        )
        .execute(&self.pool)
        .await
        .map_err(map_db_error)?;

        self.find_by_owner(owner_id)
            .await?
            .ok_or(DashboardsError::Internal)
    }
}
