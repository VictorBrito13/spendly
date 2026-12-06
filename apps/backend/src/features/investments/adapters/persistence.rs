use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use sqlx::{FromRow, MySql, MySqlPool, QueryBuilder};
use uuid::Uuid;

use crate::features::investments::application::ports::{
    BalanceSnapshotRepository, InvestmentCatalogReader, InvestmentOpRepository, OpFilter,
};
use crate::features::investments::domain::{
    AssetInfo, BalanceSnapshot, CustodianInfo, InvestmentError, InvestmentOp, InvestmentOpType,
    OpSource, Quantity, SnapshotSource,
};
use crate::shared::domain::money::{Currency, Money};

fn map_db_error(error: sqlx::Error) -> InvestmentError {
    if let Some(db_error) = error.as_database_error() {
        if db_error.is_unique_violation() {
            return InvestmentError::Duplicate;
        }
    }
    if matches!(error, sqlx::Error::RowNotFound) {
        return InvestmentError::NotFound;
    }
    tracing::error!(error = %error, "investment repository error");
    InvestmentError::Internal
}

#[derive(FromRow)]
struct InvestmentOpRow {
    id: Uuid,
    owner_id: Uuid,
    date: NaiveDate,
    asset_id: Uuid,
    op_type: String,
    quantity: Decimal,
    fiat_amount: Option<Decimal>,
    fiat_currency: String,
    price_usd: Option<Decimal>,
    fee_usd: Decimal,
    custodian_id: Option<Uuid>,
    custodian_to_id: Option<Uuid>,
    conversion_id: Option<Uuid>,
    note: Option<String>,
    source: String,
    external_id: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    deleted_at: Option<DateTime<Utc>>,
}

impl TryFrom<InvestmentOpRow> for InvestmentOp {
    type Error = InvestmentError;

    fn try_from(row: InvestmentOpRow) -> Result<Self, Self::Error> {
        let op_type = InvestmentOpType::parse(&row.op_type).ok_or_else(|| {
            tracing::error!(value = %row.op_type, "unknown investment op type");
            InvestmentError::Internal
        })?;
        let source = OpSource::parse(&row.source).ok_or_else(|| {
            tracing::error!(value = %row.source, "unknown investment op source");
            InvestmentError::Internal
        })?;
        let fiat_currency = Currency::parse(&row.fiat_currency).ok_or_else(|| {
            tracing::error!(value = %row.fiat_currency, "unknown investment fiat currency");
            InvestmentError::Internal
        })?;
        let fiat_amount = row
            .fiat_amount
            .map(|amount| Money::new(amount, fiat_currency));
        let price_usd = row
            .price_usd
            .map(|amount| Money::new(amount, Currency::Usd));

        Ok(Self {
            id: row.id,
            owner_id: row.owner_id,
            date: row.date,
            asset_id: row.asset_id,
            op_type,
            quantity: Quantity::new(row.quantity),
            fiat_amount,
            fiat_currency,
            price_usd,
            fee_usd: Money::new(row.fee_usd, Currency::Usd),
            custodian_id: row.custodian_id,
            custodian_to_id: row.custodian_to_id,
            conversion_id: row.conversion_id,
            note: row.note,
            source,
            external_id: row.external_id,
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
        })
    }
}

pub struct MySqlInvestmentOpRepository {
    pool: MySqlPool,
}

impl MySqlInvestmentOpRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl InvestmentOpRepository for MySqlInvestmentOpRepository {
    async fn list(
        &self,
        owner_id: Uuid,
        filter: &OpFilter,
    ) -> Result<Vec<InvestmentOp>, InvestmentError> {
        let mut builder: QueryBuilder<MySql> = QueryBuilder::new(
            "SELECT id, owner_id, date, asset_id, type AS op_type, quantity, fiat_amount, \
             fiat_currency, price_usd, fee_usd, custodian_id, custodian_to_id, conversion_id, \
             note, source, external_id, created_at, updated_at, deleted_at \
             FROM investment_ops WHERE owner_id = ",
        );
        builder.push_bind(owner_id);
        builder.push(" AND deleted_at IS NULL");

        if let Some(from) = filter.from {
            builder.push(" AND date >= ");
            builder.push_bind(from);
        }
        if let Some(to) = filter.to {
            builder.push(" AND date <= ");
            builder.push_bind(to);
        }
        if let Some(asset_id) = filter.asset_id {
            builder.push(" AND asset_id = ");
            builder.push_bind(asset_id);
        }
        if let Some(custodian_id) = filter.custodian_id {
            builder.push(" AND (custodian_id = ");
            builder.push_bind(custodian_id);
            builder.push(" OR custodian_to_id = ");
            builder.push_bind(custodian_id);
            builder.push(")");
        }
        if let Some(op_type) = filter.op_type {
            builder.push(" AND type = ");
            builder.push_bind(op_type.as_str());
        }
        if let Some(cursor) = filter.cursor {
            let cursor_row = sqlx::query!(
                r#"SELECT date, created_at AS `created_at: DateTime<Utc>`
                   FROM investment_ops
                   WHERE id = ? AND owner_id = ? AND deleted_at IS NULL"#,
                cursor,
                owner_id,
            )
            .fetch_optional(&self.pool)
            .await
            .map_err(map_db_error)?;
            if let Some(cursor_row) = cursor_row {
                builder.push(" AND (date, created_at, id) > (");
                builder.push_bind(cursor_row.date);
                builder.push(", ");
                builder.push_bind(cursor_row.created_at);
                builder.push(", ");
                builder.push_bind(cursor);
                builder.push(")");
            }
        }

        builder.push(" ORDER BY date ASC, created_at ASC, id ASC LIMIT ");
        builder.push_bind(i64::from(filter.limit_or_default()));

        let rows: Vec<InvestmentOpRow> = builder
            .build_query_as()
            .fetch_all(&self.pool)
            .await
            .map_err(map_db_error)?;

        rows.into_iter().map(InvestmentOp::try_from).collect()
    }

    async fn find_live(
        &self,
        owner_id: Uuid,
        id: Uuid,
    ) -> Result<Option<InvestmentOp>, InvestmentError> {
        let row = sqlx::query_as!(
            InvestmentOpRow,
            r#"SELECT id as "id!: Uuid", owner_id as "owner_id!: Uuid", date,
                      asset_id as "asset_id!: Uuid", type as "op_type",
                      quantity as "quantity!: Decimal",
                      fiat_amount as "fiat_amount: Decimal", fiat_currency,
                      price_usd as "price_usd: Decimal",
                      fee_usd as "fee_usd!: Decimal",
                      custodian_id as "custodian_id: Uuid",
                      custodian_to_id as "custodian_to_id: Uuid",
                      conversion_id as "conversion_id: Uuid", note, source, external_id,
                      created_at as "created_at!: DateTime<Utc>",
                      updated_at as "updated_at!: DateTime<Utc>",
                      deleted_at as "deleted_at: DateTime<Utc>"
               FROM investment_ops
               WHERE id = ? AND owner_id = ? AND deleted_at IS NULL"#,
            id,
            owner_id,
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(map_db_error)?;

        row.map(InvestmentOp::try_from).transpose()
    }

    async fn find_by_external_id(
        &self,
        owner_id: Uuid,
        source: OpSource,
        external_id: &str,
    ) -> Result<Option<InvestmentOp>, InvestmentError> {
        let row = sqlx::query_as!(
            InvestmentOpRow,
            r#"SELECT id as "id!: Uuid", owner_id as "owner_id!: Uuid", date,
                      asset_id as "asset_id!: Uuid", type as "op_type",
                      quantity as "quantity!: Decimal",
                      fiat_amount as "fiat_amount: Decimal", fiat_currency,
                      price_usd as "price_usd: Decimal",
                      fee_usd as "fee_usd!: Decimal",
                      custodian_id as "custodian_id: Uuid",
                      custodian_to_id as "custodian_to_id: Uuid",
                      conversion_id as "conversion_id: Uuid", note, source, external_id,
                      created_at as "created_at!: DateTime<Utc>",
                      updated_at as "updated_at!: DateTime<Utc>",
                      deleted_at as "deleted_at: DateTime<Utc>"
               FROM investment_ops
               WHERE owner_id = ? AND source = ? AND external_id = ?"#,
            owner_id,
            source.as_str(),
            external_id,
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(map_db_error)?;

        row.map(InvestmentOp::try_from).transpose()
    }

    async fn list_live_until(
        &self,
        owner_id: Uuid,
        as_of: NaiveDate,
    ) -> Result<Vec<InvestmentOp>, InvestmentError> {
        let rows = sqlx::query_as!(
            InvestmentOpRow,
            r#"SELECT id as "id!: Uuid", owner_id as "owner_id!: Uuid", date,
                      asset_id as "asset_id!: Uuid", type as "op_type",
                      quantity as "quantity!: Decimal",
                      fiat_amount as "fiat_amount: Decimal", fiat_currency,
                      price_usd as "price_usd: Decimal",
                      fee_usd as "fee_usd!: Decimal",
                      custodian_id as "custodian_id: Uuid",
                      custodian_to_id as "custodian_to_id: Uuid",
                      conversion_id as "conversion_id: Uuid", note, source, external_id,
                      created_at as "created_at!: DateTime<Utc>",
                      updated_at as "updated_at!: DateTime<Utc>",
                      deleted_at as "deleted_at: DateTime<Utc>"
               FROM investment_ops
               WHERE owner_id = ? AND deleted_at IS NULL AND date <= ?
               ORDER BY date ASC, created_at ASC, id ASC"#,
            owner_id,
            as_of,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_db_error)?;

        rows.into_iter().map(InvestmentOp::try_from).collect()
    }

    async fn timeline(&self, owner_id: Uuid) -> Result<Vec<InvestmentOp>, InvestmentError> {
        let rows = sqlx::query_as!(
            InvestmentOpRow,
            r#"SELECT id as "id!: Uuid", owner_id as "owner_id!: Uuid", date,
                      asset_id as "asset_id!: Uuid", type as "op_type",
                      quantity as "quantity!: Decimal",
                      fiat_amount as "fiat_amount: Decimal", fiat_currency,
                      price_usd as "price_usd: Decimal",
                      fee_usd as "fee_usd!: Decimal",
                      custodian_id as "custodian_id: Uuid",
                      custodian_to_id as "custodian_to_id: Uuid",
                      conversion_id as "conversion_id: Uuid", note, source, external_id,
                      created_at as "created_at!: DateTime<Utc>",
                      updated_at as "updated_at!: DateTime<Utc>",
                      deleted_at as "deleted_at: DateTime<Utc>"
               FROM investment_ops
               WHERE owner_id = ? AND deleted_at IS NULL
               ORDER BY date ASC, created_at ASC, id ASC"#,
            owner_id,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_db_error)?;

        rows.into_iter().map(InvestmentOp::try_from).collect()
    }

    async fn create(&self, op: &InvestmentOp) -> Result<(), InvestmentError> {
        sqlx::query!(
            r#"INSERT INTO investment_ops
               (id, owner_id, date, asset_id, type, quantity, fiat_amount, fiat_currency,
                price_usd, fee_usd, custodian_id, custodian_to_id, conversion_id, note,
                source, external_id, created_at, updated_at)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
            op.id,
            op.owner_id,
            op.date,
            op.asset_id,
            op.op_type.as_str(),
            op.quantity.decimal(),
            op.fiat_amount.as_ref().map(|money| money.amount),
            op.fiat_currency.as_str(),
            op.price_usd.as_ref().map(|money| money.amount),
            op.fee_usd.amount,
            op.custodian_id,
            op.custodian_to_id,
            op.conversion_id,
            op.note.as_deref(),
            op.source.as_str(),
            op.external_id.as_deref(),
            op.created_at,
            op.updated_at,
        )
        .execute(&self.pool)
        .await
        .map_err(map_db_error)?;
        Ok(())
    }

    async fn create_pair(
        &self,
        first: &InvestmentOp,
        second: &InvestmentOp,
    ) -> Result<(), InvestmentError> {
        let mut tx = self.pool.begin().await.map_err(map_db_error)?;

        sqlx::query!(
            r#"INSERT INTO investment_ops
               (id, owner_id, date, asset_id, type, quantity, fiat_amount, fiat_currency,
                price_usd, fee_usd, custodian_id, custodian_to_id, conversion_id, note,
                source, external_id, created_at, updated_at)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
            first.id,
            first.owner_id,
            first.date,
            first.asset_id,
            first.op_type.as_str(),
            first.quantity.decimal(),
            first.fiat_amount.as_ref().map(|money| money.amount),
            first.fiat_currency.as_str(),
            first.price_usd.as_ref().map(|money| money.amount),
            first.fee_usd.amount,
            first.custodian_id,
            first.custodian_to_id,
            first.conversion_id,
            first.note.as_deref(),
            first.source.as_str(),
            first.external_id.as_deref(),
            first.created_at,
            first.updated_at,
        )
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        sqlx::query!(
            r#"INSERT INTO investment_ops
               (id, owner_id, date, asset_id, type, quantity, fiat_amount, fiat_currency,
                price_usd, fee_usd, custodian_id, custodian_to_id, conversion_id, note,
                source, external_id, created_at, updated_at)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
            second.id,
            second.owner_id,
            second.date,
            second.asset_id,
            second.op_type.as_str(),
            second.quantity.decimal(),
            second.fiat_amount.as_ref().map(|money| money.amount),
            second.fiat_currency.as_str(),
            second.price_usd.as_ref().map(|money| money.amount),
            second.fee_usd.amount,
            second.custodian_id,
            second.custodian_to_id,
            second.conversion_id,
            second.note.as_deref(),
            second.source.as_str(),
            second.external_id.as_deref(),
            second.created_at,
            second.updated_at,
        )
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        tx.commit().await.map_err(map_db_error)?;
        Ok(())
    }

    async fn update(&self, op: &InvestmentOp) -> Result<(), InvestmentError> {
        let result = sqlx::query!(
            r#"UPDATE investment_ops SET
                 date = ?, asset_id = ?, type = ?, quantity = ?, fiat_amount = ?,
                 fiat_currency = ?, price_usd = ?, fee_usd = ?, custodian_id = ?,
                 custodian_to_id = ?, conversion_id = ?, note = ?, updated_at = ?
               WHERE id = ? AND owner_id = ? AND deleted_at IS NULL AND source = 'manual'"#,
            op.date,
            op.asset_id,
            op.op_type.as_str(),
            op.quantity.decimal(),
            op.fiat_amount.as_ref().map(|money| money.amount),
            op.fiat_currency.as_str(),
            op.price_usd.as_ref().map(|money| money.amount),
            op.fee_usd.amount,
            op.custodian_id,
            op.custodian_to_id,
            op.conversion_id,
            op.note.as_deref(),
            op.updated_at,
            op.id,
            op.owner_id,
        )
        .execute(&self.pool)
        .await
        .map_err(map_db_error)?;

        if result.rows_affected() == 0 {
            return Err(InvestmentError::NotFound);
        }
        Ok(())
    }

    async fn soft_delete(
        &self,
        owner_id: Uuid,
        id: Uuid,
        deleted_at: DateTime<Utc>,
    ) -> Result<(), InvestmentError> {
        let result = sqlx::query!(
            r#"UPDATE investment_ops
               SET deleted_at = ?, updated_at = ?
               WHERE id = ? AND owner_id = ? AND deleted_at IS NULL"#,
            deleted_at,
            deleted_at,
            id,
            owner_id,
        )
        .execute(&self.pool)
        .await
        .map_err(map_db_error)?;

        if result.rows_affected() == 0 {
            return Err(InvestmentError::NotFound);
        }
        Ok(())
    }
}

#[derive(FromRow)]
struct AssetRow {
    id: Uuid,
    symbol: String,
    class: String,
    kind: Option<String>,
    decimals: i32,
}

#[derive(FromRow)]
struct CustodianRow {
    id: Uuid,
    name: String,
}

pub struct MySqlInvestmentCatalogReader {
    pool: MySqlPool,
}

impl MySqlInvestmentCatalogReader {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl InvestmentCatalogReader for MySqlInvestmentCatalogReader {
    async fn asset(&self, id: Uuid) -> Result<Option<AssetInfo>, InvestmentError> {
        let row = sqlx::query_as!(
            AssetRow,
            r#"SELECT id as "id!: Uuid", symbol, class, kind, decimals
               FROM assets WHERE id = ?"#,
            id,
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(map_db_error)?;

        let decoded = row
            .map(|row| {
                let decimals = u8::try_from(row.decimals).map_err(|_| {
                    tracing::error!(value = row.decimals, "asset decimals out of u8 range");
                    InvestmentError::Internal
                })?;
                Ok(AssetInfo {
                    id: row.id,
                    symbol: row.symbol,
                    class: row.class,
                    kind: row.kind,
                    decimals,
                })
            })
            .transpose()?;
        Ok(decoded)
    }

    async fn custodian(&self, id: Uuid) -> Result<Option<CustodianInfo>, InvestmentError> {
        let row = sqlx::query_as!(
            CustodianRow,
            r#"SELECT id as "id!: Uuid", name FROM custodians WHERE id = ?"#,
            id,
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(map_db_error)?;

        Ok(row.map(|row| CustodianInfo {
            id: row.id,
            name: row.name,
        }))
    }
}

#[derive(FromRow)]
struct BalanceSnapshotRow {
    id: Uuid,
    owner_id: Uuid,
    date: NaiveDate,
    custodian_id: Uuid,
    asset_id: Uuid,
    quantity: Decimal,
    source: String,
    created_at: DateTime<Utc>,
}

impl TryFrom<BalanceSnapshotRow> for BalanceSnapshot {
    type Error = InvestmentError;

    fn try_from(row: BalanceSnapshotRow) -> Result<Self, Self::Error> {
        let source = SnapshotSource::parse(&row.source).ok_or_else(|| {
            tracing::error!(value = %row.source, "unknown balance snapshot source");
            InvestmentError::Internal
        })?;
        Ok(Self {
            id: row.id,
            owner_id: row.owner_id,
            date: row.date,
            custodian_id: row.custodian_id,
            asset_id: row.asset_id,
            quantity: Quantity::new(row.quantity),
            source,
            created_at: row.created_at,
        })
    }
}

pub struct MySqlBalanceSnapshotRepository {
    pool: MySqlPool,
}

impl MySqlBalanceSnapshotRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl BalanceSnapshotRepository for MySqlBalanceSnapshotRepository {
    async fn create(&self, snapshot: &BalanceSnapshot) -> Result<(), InvestmentError> {
        sqlx::query!(
            r#"INSERT INTO balance_snapshots
               (id, owner_id, date, custodian_id, asset_id, quantity, source, created_at)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?)"#,
            snapshot.id,
            snapshot.owner_id,
            snapshot.date,
            snapshot.custodian_id,
            snapshot.asset_id,
            snapshot.quantity.decimal(),
            snapshot.source.as_str(),
            snapshot.created_at,
        )
        .execute(&self.pool)
        .await
        .map_err(map_db_error)?;
        Ok(())
    }

    async fn list_for_owner(
        &self,
        owner_id: Uuid,
        from: NaiveDate,
        to: NaiveDate,
    ) -> Result<Vec<BalanceSnapshot>, InvestmentError> {
        let rows = sqlx::query_as!(
            BalanceSnapshotRow,
            r#"SELECT id as "id!: Uuid", owner_id as "owner_id!: Uuid", date,
                      custodian_id as "custodian_id!: Uuid",
                      asset_id as "asset_id!: Uuid",
                      quantity as "quantity!: Decimal", source,
                      created_at as "created_at!: DateTime<Utc>"
               FROM balance_snapshots
               WHERE owner_id = ? AND date >= ? AND date <= ?
               ORDER BY date ASC, created_at ASC, id ASC"#,
            owner_id,
            from,
            to,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_db_error)?;

        rows.into_iter().map(BalanceSnapshot::try_from).collect()
    }
}
