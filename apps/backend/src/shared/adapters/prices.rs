use async_trait::async_trait;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::shared::application::ports::price_reader::{
    FxQuote, PriceQuote, PriceReader, PriceReaderError,
};

#[derive(Clone)]
pub struct SqlPriceReader {
    pool: MySqlPool,
}

impl SqlPriceReader {
    pub const fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl PriceReader for SqlPriceReader {
    async fn latest_price_usd(
        &self,
        asset_id: Uuid,
        as_of: NaiveDate,
    ) -> Result<Option<PriceQuote>, PriceReaderError> {
        let row = sqlx::query!(
            r#"
            select asset_id as `asset_id: Uuid`,
                   date,
                   price_usd as `price_usd: Decimal`,
                   provider
            from price_snapshots
            where asset_id = ?
              and date <= ?
            order by date desc, (provider = 'manual') desc, created_at desc
            limit 1
            "#,
            asset_id,
            as_of
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| PriceReaderError::Internal(error.to_string()))?;

        Ok(row.map(|row| PriceQuote {
            asset_id: row.asset_id,
            date: row.date,
            price_usd: row.price_usd,
            provider: row.provider,
        }))
    }

    async fn usd_mxn_rate(&self, as_of: NaiveDate) -> Result<Option<FxQuote>, PriceReaderError> {
        let row = sqlx::query!(
            r#"
            select ps.date,
                   ps.price_mxn as `price_mxn!: Decimal`,
                   ps.provider
            from price_snapshots ps
            join assets a on a.id = ps.asset_id
            where a.symbol = 'USD'
              and ps.date <= ?
              and ps.price_mxn is not null
            order by ps.date desc, (ps.provider = 'manual') desc, ps.created_at desc
            limit 1
            "#,
            as_of
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| PriceReaderError::Internal(error.to_string()))?;

        Ok(row.map(|row| FxQuote {
            date: row.date,
            usd_mxn: row.price_mxn,
            provider: row.provider,
        }))
    }
}
