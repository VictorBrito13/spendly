use async_trait::async_trait;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::features::dashboards::application::TransactionTotalsReader;
use crate::features::dashboards::domain::{
    CategorySpending, DashboardsError, LifetimeTotals, Month, MonthTotals, mxn,
};
use crate::shared::domain::money::{Currency, Money};

pub struct SqlTransactionTotalsReader {
    pool: MySqlPool,
}

impl SqlTransactionTotalsReader {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

fn map_db_error(error: sqlx::Error) -> DashboardsError {
    tracing::error!(error = %error, "dashboard transaction totals query failed");
    DashboardsError::Internal
}

#[async_trait]
impl TransactionTotalsReader for SqlTransactionTotalsReader {
    async fn monthly_totals(
        &self,
        owner_id: Uuid,
        from: Month,
        to: Month,
    ) -> Result<Vec<MonthTotals>, DashboardsError> {
        let rows = sqlx::query!(
            r#"
            select cast(year(t.date) as signed) as `year: i64`,
                   cast(month(t.date) as signed) as `month_number: i64`,
                   coalesce(sum(case when t.type = 'income' then t.amount else 0 end), 0)
                       as `income: Decimal`,
                   coalesce(sum(case
                       when t.type = 'expense'
                        and (t.category_id is null or c.counts_as_real_spending = 1)
                       then t.amount else 0 end), 0) as `real_spending: Decimal`,
                   coalesce(sum(case
                       when t.type = 'expense' and c.counts_as_real_spending = 0
                       then t.amount else 0 end), 0) as `non_real_spending: Decimal`,
                   count(*) as `row_count: i64`
            from transactions t
            left join categories c on c.id = t.category_id
            where t.owner_id = ?
              and t.status = 'confirmed'
              and t.deleted_at is null
              and t.date >= ?
              and t.date < ?
            group by cast(year(t.date) as signed), cast(month(t.date) as signed)
            order by cast(year(t.date) as signed), cast(month(t.date) as signed)
            "#,
            owner_id,
            from.start(),
            to.end_exclusive()
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_db_error)?;

        rows.into_iter()
            .map(|row| {
                let year = i32::try_from(row.year.ok_or(DashboardsError::Internal)?)
                    .map_err(|_| DashboardsError::Internal)?;
                let month = u32::try_from(row.month_number.ok_or(DashboardsError::Internal)?)
                    .map_err(|_| DashboardsError::Internal)?;
                let month = Month::new(year, month)?;
                Ok(MonthTotals {
                    month,
                    income: mxn(row.income),
                    real_spending: mxn(row.real_spending),
                    non_real_spending: mxn(row.non_real_spending),
                    has_data: row.row_count > 0,
                })
            })
            .collect()
    }

    async fn spending_by_category(
        &self,
        owner_id: Uuid,
        from: Month,
        to: Month,
    ) -> Result<Vec<CategorySpending>, DashboardsError> {
        let rows = sqlx::query!(
            r#"
            select c.id as `category_id?: Uuid`,
                   c.name as `category_name?: String`,
                   coalesce(sum(t.amount), 0) as `amount: Decimal`
            from transactions t
            left join categories c on c.id = t.category_id
            where t.owner_id = ?
              and t.status = 'confirmed'
              and t.deleted_at is null
              and t.type = 'expense'
              and (t.category_id is null or c.counts_as_real_spending = 1)
              and t.date >= ?
              and t.date < ?
            group by c.id, c.name
            order by c.name
            "#,
            owner_id,
            from.start(),
            to.end_exclusive()
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_db_error)?;

        Ok(rows
            .into_iter()
            .map(|row| CategorySpending {
                category_id: row.category_id,
                category_name: row
                    .category_name
                    .unwrap_or_else(|| "Sin categoría".to_string()),
                amount: mxn(row.amount),
            })
            .collect())
    }

    async fn lifetime_totals(
        &self,
        owner_id: Uuid,
        until: Month,
    ) -> Result<LifetimeTotals, DashboardsError> {
        let row = sqlx::query!(
            r#"
            select
                coalesce(sum(case when t.type = 'income' then t.amount else 0 end), 0)
                    as `all_income: Decimal`,
                coalesce(sum(case
                    when t.type = 'income'
                     and lower(coalesce(t.note, '')) like '%salario%'
                    then t.amount else 0 end), 0) as `salary_income: Decimal`,
                coalesce(sum(case
                    when t.type = 'expense'
                     and (t.category_id is null or c.counts_as_real_spending = 1)
                    then t.amount else 0 end), 0) as `real_spending: Decimal`,
                coalesce(sum(case
                    when t.type = 'expense' and c.counts_as_real_spending = 0
                    then t.amount else 0 end), 0) as `non_real_spending: Decimal`
            from transactions t
            left join categories c on c.id = t.category_id
            where t.owner_id = ?
              and t.status = 'confirmed'
              and t.deleted_at is null
              and t.date < ?
            "#,
            owner_id,
            until.end_exclusive()
        )
        .fetch_one(&self.pool)
        .await
        .map_err(map_db_error)?;

        Ok(LifetimeTotals {
            all_income: Money::new(row.all_income, Currency::Mxn),
            salary_income: Money::new(row.salary_income, Currency::Mxn),
            real_spending: Money::new(row.real_spending, Currency::Mxn),
            non_real_spending: Money::new(row.non_real_spending, Currency::Mxn),
        })
    }

    async fn first_transaction_date(
        &self,
        owner_id: Uuid,
    ) -> Result<Option<NaiveDate>, DashboardsError> {
        let row = sqlx::query!(
            r#"
            select min(t.date) as `date?: NaiveDate`
            from transactions t
            where t.owner_id = ?
              and t.status = 'confirmed'
              and t.deleted_at is null
            "#,
            owner_id
        )
        .fetch_one(&self.pool)
        .await
        .map_err(map_db_error)?;

        Ok(row.date)
    }

    async fn has_any_data(&self, owner_id: Uuid) -> Result<bool, DashboardsError> {
        let count = sqlx::query_scalar!(
            r#"
            select cast(count(*) as signed) as `count: i64`
            from (
                select 1
                from transactions t
                where t.owner_id = ?
                  and t.status = 'confirmed'
                  and t.deleted_at is null
                limit 1
            ) existing
            "#,
            owner_id
        )
        .fetch_one(&self.pool)
        .await
        .map_err(map_db_error)?;

        Ok(count > 0)
    }
}
