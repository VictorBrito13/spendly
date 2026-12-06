use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::features::prices::application::{AssetTarget, PriceRepository};
use crate::features::prices::domain::{
    PriceError, PriceSnapshot, PricedAsset, ProviderId, SnapshotWithSymbol,
};

#[derive(Debug)]
struct SnapshotRow {
    id: Uuid,
    date: NaiveDate,
    asset_id: Uuid,
    price_usd: Decimal,
    price_mxn: Option<Decimal>,
    provider: String,
    created_at: DateTime<Utc>,
}

impl SnapshotRow {
    fn into_snapshot(self) -> Result<PriceSnapshot, PriceError> {
        let provider = ProviderId::parse(&self.provider).ok_or_else(|| {
            tracing::error!(provider = %self.provider, "unknown price provider in database");
            PriceError::Internal
        })?;
        Ok(PriceSnapshot {
            id: self.id,
            date: self.date,
            asset_id: self.asset_id,
            price_usd: self.price_usd,
            price_mxn: self.price_mxn,
            provider,
            created_at: self.created_at,
        })
    }
}

#[derive(Debug)]
struct SnapshotWithSymbolRow {
    id: Uuid,
    date: NaiveDate,
    asset_id: Uuid,
    price_usd: Decimal,
    price_mxn: Option<Decimal>,
    provider: String,
    created_at: DateTime<Utc>,
    symbol: String,
}

pub struct MySqlPriceRepository {
    pool: MySqlPool,
}

impl MySqlPriceRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl PriceRepository for MySqlPriceRepository {
    async fn list_refresh_targets(&self) -> Result<Vec<AssetTarget>, PriceError> {
        let rows = sqlx::query!(
            r#"
            select id as `id!: Uuid`, symbol
            from assets
            where (class = 'crypto' and kind in ('coin', 'stablecoin'))
               or (class = 'commodity' and kind = 'metal')
               or symbol = 'USD'
            order by symbol
            "#
        )
        .fetch_all(&self.pool)
        .await
        .map_err(read_error)?;

        Ok(rows
            .into_iter()
            .map(|row| AssetTarget {
                id: row.id,
                symbol: row.symbol,
            })
            .collect())
    }

    async fn find_asset(&self, id: Uuid) -> Result<Option<PricedAsset>, PriceError> {
        let row = sqlx::query!(
            r#"select id as `id!: Uuid`, symbol from assets where id = ?"#,
            id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(read_error)?;

        Ok(row.map(|row| PricedAsset {
            id: row.id,
            symbol: row.symbol,
        }))
    }

    async fn find_asset_by_symbol(&self, symbol: &str) -> Result<Option<PricedAsset>, PriceError> {
        let row = sqlx::query!(
            r#"select id as `id!: Uuid`, symbol from assets where symbol = ?"#,
            symbol
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(read_error)?;

        Ok(row.map(|row| PricedAsset {
            id: row.id,
            symbol: row.symbol,
        }))
    }

    async fn has_snapshot(&self, date: NaiveDate, asset_id: Uuid) -> Result<bool, PriceError> {
        let count = sqlx::query_scalar!(
            r#"
            select cast(count(*) as signed) as `count!: i64`
            from price_snapshots
            where `date` = ? and asset_id = ?
            "#,
            date,
            asset_id
        )
        .fetch_one(&self.pool)
        .await
        .map_err(read_error)?;

        Ok(count > 0)
    }

    async fn has_manual_snapshot(
        &self,
        date: NaiveDate,
        asset_id: Uuid,
    ) -> Result<bool, PriceError> {
        let count = sqlx::query_scalar!(
            r#"
            select cast(count(*) as signed) as `count!: i64`
            from price_snapshots
            where `date` = ? and asset_id = ? and provider = 'manual'
            "#,
            date,
            asset_id
        )
        .fetch_one(&self.pool)
        .await
        .map_err(read_error)?;

        Ok(count > 0)
    }

    async fn find_snapshot(
        &self,
        date: NaiveDate,
        asset_id: Uuid,
        provider: ProviderId,
    ) -> Result<Option<PriceSnapshot>, PriceError> {
        let row = sqlx::query_as!(
            SnapshotRow,
            r#"
            select id as `id!: Uuid`,
                   `date` as `date!: NaiveDate`,
                   asset_id as `asset_id!: Uuid`,
                   price_usd as `price_usd!: Decimal`,
                   price_mxn as `price_mxn: Decimal`,
                   provider,
                   created_at as `created_at!: DateTime<Utc>`
            from price_snapshots
            where `date` = ? and asset_id = ? and provider = ?
            "#,
            date,
            asset_id,
            provider.as_str()
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(read_error)?;

        row.map(SnapshotRow::into_snapshot).transpose()
    }

    async fn upsert(&self, snapshot: &PriceSnapshot) -> Result<(), PriceError> {
        sqlx::query!(
            r#"
            insert into price_snapshots
                (id, `date`, asset_id, price_usd, price_mxn, provider)
            values (?, ?, ?, ?, ?, ?)
            on duplicate key update
                price_usd = ?,
                price_mxn = ?,
                created_at = current_timestamp
            "#,
            snapshot.id,
            snapshot.date,
            snapshot.asset_id,
            snapshot.price_usd,
            snapshot.price_mxn,
            snapshot.provider.as_str(),
            snapshot.price_usd,
            snapshot.price_mxn
        )
        .execute(&self.pool)
        .await
        .map_err(write_error)?;

        Ok(())
    }

    async fn create(&self, snapshot: &PriceSnapshot) -> Result<(), PriceError> {
        sqlx::query!(
            r#"
            insert into price_snapshots
                (id, `date`, asset_id, price_usd, price_mxn, provider)
            values (?, ?, ?, ?, ?, ?)
            "#,
            snapshot.id,
            snapshot.date,
            snapshot.asset_id,
            snapshot.price_usd,
            snapshot.price_mxn,
            snapshot.provider.as_str()
        )
        .execute(&self.pool)
        .await
        .map_err(write_error)?;

        Ok(())
    }

    async fn latest(
        &self,
        asset_id: Uuid,
        as_of: NaiveDate,
    ) -> Result<Option<PriceSnapshot>, PriceError> {
        let row = sqlx::query_as!(
            SnapshotRow,
            r#"
            select id as `id!: Uuid`,
                   `date` as `date!: NaiveDate`,
                   asset_id as `asset_id!: Uuid`,
                   price_usd as `price_usd!: Decimal`,
                   price_mxn as `price_mxn: Decimal`,
                   provider,
                   created_at as `created_at!: DateTime<Utc>`
            from price_snapshots
            where asset_id = ? and `date` <= ?
            order by `date` desc, (provider = 'manual') desc, created_at desc
            limit 1
            "#,
            asset_id,
            as_of
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(read_error)?;

        row.map(SnapshotRow::into_snapshot).transpose()
    }

    async fn latest_all(&self, as_of: NaiveDate) -> Result<Vec<SnapshotWithSymbol>, PriceError> {
        let rows = sqlx::query_as!(
            SnapshotWithSymbolRow,
            r#"
            select x.id as `id!: Uuid`,
                   x.`date` as `date!: NaiveDate`,
                   x.asset_id as `asset_id!: Uuid`,
                   x.price_usd as `price_usd!: Decimal`,
                   x.price_mxn as `price_mxn: Decimal`,
                   x.provider,
                   x.created_at as `created_at!: DateTime<Utc>`,
                   a.symbol
            from (
                select ps.id,
                       ps.`date`,
                       ps.asset_id,
                       ps.price_usd,
                       ps.price_mxn,
                       ps.provider,
                       ps.created_at,
                       row_number() over (
                           partition by ps.asset_id
                           order by ps.`date` desc, (ps.provider = 'manual') desc, ps.created_at desc
                       ) as rn
                from price_snapshots ps
                where ps.`date` <= ?
            ) x
            join assets a on a.id = x.asset_id
            where x.rn = 1
            order by a.symbol
            "#,
            as_of
        )
        .fetch_all(&self.pool)
        .await
        .map_err(read_error)?;

        rows.into_iter()
            .map(|row| {
                let provider = ProviderId::parse(&row.provider).ok_or_else(|| {
                    tracing::error!(provider = %row.provider, "unknown price provider in database");
                    PriceError::Internal
                })?;
                Ok(SnapshotWithSymbol {
                    snapshot: PriceSnapshot {
                        id: row.id,
                        date: row.date,
                        asset_id: row.asset_id,
                        price_usd: row.price_usd,
                        price_mxn: row.price_mxn,
                        provider,
                        created_at: row.created_at,
                    },
                    symbol: row.symbol,
                })
            })
            .collect()
    }

    async fn latest_fx(&self, as_of: NaiveDate) -> Result<Option<PriceSnapshot>, PriceError> {
        let row = sqlx::query_as!(
            SnapshotRow,
            r#"
            select ps.id as `id!: Uuid`,
                   ps.`date` as `date!: NaiveDate`,
                   ps.asset_id as `asset_id!: Uuid`,
                   ps.price_usd as `price_usd!: Decimal`,
                   ps.price_mxn as `price_mxn: Decimal`,
                   ps.provider,
                   ps.created_at as `created_at!: DateTime<Utc>`
            from price_snapshots ps
            join assets a on a.id = ps.asset_id
            where a.symbol = 'USD'
              and ps.`date` <= ?
              and ps.price_mxn is not null
            order by ps.`date` desc, (ps.provider = 'manual') desc, ps.created_at desc
            limit 1
            "#,
            as_of
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(read_error)?;

        row.map(SnapshotRow::into_snapshot).transpose()
    }
}

fn read_error(error: sqlx::Error) -> PriceError {
    if matches!(error, sqlx::Error::RowNotFound) {
        return PriceError::SnapshotNotFound;
    }
    tracing::error!(error = %error, "price repository read error");
    PriceError::Internal
}

fn write_error(error: sqlx::Error) -> PriceError {
    if let Some(database_error) = error.as_database_error() {
        if database_error.is_unique_violation() {
            return PriceError::SnapshotExists;
        }
        if database_error.is_foreign_key_violation() {
            return PriceError::AssetNotFound;
        }
        if database_error.is_check_violation() {
            return PriceError::InvalidPrice("database rejected a non-positive price".to_string());
        }
    }
    tracing::error!(error = %error, "price repository write error");
    PriceError::Internal
}
