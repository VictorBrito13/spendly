use std::sync::Arc;

use async_trait::async_trait;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::features::investments::application::InvestmentsService;
use crate::shared::application::ports::portfolio_reader::{
    MonthInvestment, PortfolioReader, PortfolioReaderError, PortfolioSnapshot,
};
use crate::shared::domain::money::{Currency, Money};

pub struct InvestmentsPortfolioReader {
    service: Arc<InvestmentsService>,
    pool: MySqlPool,
}

impl InvestmentsPortfolioReader {
    pub fn new(service: Arc<InvestmentsService>, pool: MySqlPool) -> Self {
        Self { service, pool }
    }
}

#[async_trait]
impl PortfolioReader for InvestmentsPortfolioReader {
    async fn snapshot(
        &self,
        owner_id: Uuid,
        as_of: NaiveDate,
    ) -> Result<PortfolioSnapshot, PortfolioReaderError> {
        let view = self
            .service
            .get_portfolio(owner_id, Some(as_of), Currency::Mxn)
            .await
            .map_err(|error| PortfolioReaderError::Internal(error.to_string()))?;
        let summary = view.summary;

        Ok(PortfolioSnapshot {
            total_value_mxn: summary.total_value_mxn,
            liquid_value_mxn: summary.liquid_value_mxn,
            volatile_value_mxn: summary.volatile_value_mxn,
            net_invested_mxn: summary.net_invested_mxn,
            realized_pnl_mxn: summary.realized_pnl_mxn,
            unrealized_pnl_mxn: summary.unrealized_pnl_mxn,
            return_pct: summary.return_pct,
            fees_usd_total: summary.fees_usd_total,
            fees_mxn_total: summary.fees_mxn_total,
            priced_at: summary.priced_at,
            stale_prices: summary.stale_price_assets,
            unpriced_assets: summary.unpriced_assets,
        })
    }

    async fn net_invested_by_month(
        &self,
        owner_id: Uuid,
        from: NaiveDate,
        to: NaiveDate,
    ) -> Result<Vec<MonthInvestment>, PortfolioReaderError> {
        let rows = sqlx::query!(
            r#"
            select date_sub(o.date, interval (dayofmonth(o.date) - 1) day) as `month!: NaiveDate`,
                   coalesce(sum(case
                     when o.type = 'buy' then o.fiat_amount
                     when o.type = 'sell' then -o.fiat_amount
                     else 0
                   end), 0) as `contributed: Decimal`
            from investment_ops o
            where o.owner_id = ?
              and o.deleted_at is null
              and o.fiat_currency = 'MXN'
              and o.date between ? and ?
            group by date_sub(o.date, interval (dayofmonth(o.date) - 1) day)
            order by date_sub(o.date, interval (dayofmonth(o.date) - 1) day)
            "#,
            owner_id,
            from,
            to
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|error| PortfolioReaderError::Internal(error.to_string()))?;

        Ok(rows
            .into_iter()
            .map(|row| MonthInvestment {
                month: row.month,
                contributed: Money::new(row.contributed, Currency::Mxn),
            })
            .collect())
    }

    async fn net_invested_volatile(
        &self,
        owner_id: Uuid,
        from: NaiveDate,
        to: NaiveDate,
    ) -> Result<Money, PortfolioReaderError> {
        let row = sqlx::query!(
            r#"
            select coalesce(sum(case
                     when o.type = 'buy' then o.fiat_amount
                     when o.type = 'sell' then -o.fiat_amount
                     else 0
                   end), 0) as `total: Decimal`
            from investment_ops o
            join assets a on a.id = o.asset_id
            where o.owner_id = ?
              and o.deleted_at is null
              and o.fiat_currency = 'MXN'
              and o.date between ? and ?
              and ((a.class = 'crypto' and a.kind = 'coin') or a.class = 'commodity')
            "#,
            owner_id,
            from,
            to
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|error| PortfolioReaderError::Internal(error.to_string()))?;

        Ok(Money::new(row.total, Currency::Mxn))
    }

    async fn fees_paid(
        &self,
        owner_id: Uuid,
        from: NaiveDate,
        to: NaiveDate,
    ) -> Result<Money, PortfolioReaderError> {
        let row = sqlx::query!(
            r#"
            select coalesce(sum(o.fee_usd), 0) as `fees_usd: Decimal`,
                   (select ps.price_mxn
                    from price_snapshots ps
                    join assets a on a.id = ps.asset_id
                    where a.symbol = 'USD'
                      and ps.price_mxn is not null
                      and ps.date <= ?
                    order by ps.date desc, (ps.provider = 'manual') desc, ps.created_at desc
                    limit 1) as `rate: Decimal`
            from investment_ops o
            where o.owner_id = ?
              and o.deleted_at is null
              and o.date between ? and ?
            "#,
            to,
            owner_id,
            from,
            to
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|error| PortfolioReaderError::Internal(error.to_string()))?;

        let rate = match row.rate {
            Some(rate) => rate,
            None => {
                // The requested window may predate the first stored USD quote
                // (e.g. the last complete month before a refresh). Fall back to
                // the most recent known rate so the dashboard stays available.
                let latest = sqlx::query!(
                    r#"
                    select ps.price_mxn as `rate?: Decimal`
                    from price_snapshots ps
                    join assets a on a.id = ps.asset_id
                    where a.symbol = 'USD'
                      and ps.price_mxn is not null
                    order by ps.date desc, (ps.provider = 'manual') desc, ps.created_at desc
                    limit 1
                    "#,
                )
                .fetch_optional(&self.pool)
                .await
                .map_err(|error| PortfolioReaderError::Internal(error.to_string()))?;

                match latest.and_then(|row| row.rate) {
                    Some(rate) => rate,
                    None if row.fees_usd.is_zero() => {
                        return Ok(Money::zero(Currency::Mxn));
                    }
                    None => {
                        return Err(PortfolioReaderError::Unavailable(
                            "usd_mxn_rate_missing".to_string(),
                        ));
                    }
                }
            }
        };
        let fees_mxn = row.fees_usd.checked_mul(rate).ok_or_else(|| {
            PortfolioReaderError::Internal("fees conversion overflow".to_string())
        })?;

        Ok(Money::new(fees_mxn, Currency::Mxn))
    }
}
