use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use sqlx::mysql::{MySql, MySqlPool};
use sqlx::{FromRow, QueryBuilder};
use uuid::Uuid;

use crate::features::transactions::application::ports::{
    PageRequest, TransactionFilter, TransactionRepository,
};
use crate::features::transactions::domain::{
    Transaction, TransactionError, TransactionSource, TransactionStatus, TransactionType,
};
use crate::shared::domain::money::{Currency, Money};

const SELECT_COLUMNS: &str = "SELECT id AS id, owner_id AS owner_id, date AS date, \
    type AS transaction_type, amount AS amount, currency AS currency, \
    category_id AS category_id, note AS note, custodian_id AS custodian_id, \
    custodian_to_id AS custodian_to_id, source AS source, external_id AS external_id, \
    status AS status, created_at AS created_at, updated_at AS updated_at, \
    deleted_at AS deleted_at FROM transactions";

#[derive(Debug, FromRow)]
struct TransactionRow {
    id: Uuid,
    owner_id: Uuid,
    date: NaiveDate,
    transaction_type: String,
    amount: Decimal,
    currency: String,
    category_id: Option<Uuid>,
    note: Option<String>,
    custodian_id: Option<Uuid>,
    custodian_to_id: Option<Uuid>,
    source: String,
    external_id: Option<String>,
    status: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    deleted_at: Option<DateTime<Utc>>,
}

impl TryFrom<TransactionRow> for Transaction {
    type Error = TransactionError;

    fn try_from(row: TransactionRow) -> Result<Self, Self::Error> {
        let transaction_type = TransactionType::parse(&row.transaction_type).ok_or_else(|| {
            tracing::error!(value = %row.transaction_type, "unknown transaction type");
            TransactionError::Internal
        })?;
        let source = TransactionSource::parse(&row.source).ok_or_else(|| {
            tracing::error!(value = %row.source, "unknown transaction source");
            TransactionError::Internal
        })?;
        let status = TransactionStatus::parse(&row.status).ok_or_else(|| {
            tracing::error!(value = %row.status, "unknown transaction status");
            TransactionError::Internal
        })?;
        let currency = Currency::parse(&row.currency).ok_or_else(|| {
            tracing::error!(value = %row.currency, "unknown transaction currency");
            TransactionError::Internal
        })?;

        Ok(Self {
            id: row.id,
            owner_id: row.owner_id,
            date: row.date,
            transaction_type,
            money: Money::new(row.amount.normalize(), currency),
            category_id: row.category_id,
            note: row.note,
            custodian_id: row.custodian_id,
            custodian_to_id: row.custodian_to_id,
            source,
            external_id: row.external_id,
            status,
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
        })
    }
}

pub struct MySqlTransactionRepository {
    pool: MySqlPool,
}

impl MySqlTransactionRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TransactionRepository for MySqlTransactionRepository {
    async fn create(&self, transaction: &Transaction) -> Result<(), TransactionError> {
        sqlx::query!(
            r#"INSERT INTO transactions
               (id, owner_id, date, type, amount, currency, category_id, note,
                custodian_id, custodian_to_id, source, external_id, status,
                created_at, updated_at, deleted_at)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, NULL)"#,
            transaction.id,
            transaction.owner_id,
            transaction.date,
            transaction.transaction_type.as_str(),
            transaction.money.amount,
            transaction.money.currency.as_str(),
            transaction.category_id,
            transaction.note.as_deref(),
            transaction.custodian_id,
            transaction.custodian_to_id,
            transaction.source.as_str(),
            transaction.external_id.as_deref(),
            transaction.status.as_str(),
            transaction.created_at,
            transaction.updated_at,
        )
        .execute(&self.pool)
        .await
        .map_err(map_write_error)?;
        Ok(())
    }

    async fn find_by_id(
        &self,
        owner_id: Uuid,
        id: Uuid,
    ) -> Result<Option<Transaction>, TransactionError> {
        let row = sqlx::query_as!(
            TransactionRow,
            r#"SELECT id as "id!: Uuid", owner_id as "owner_id!: Uuid",
                      date as "date!: NaiveDate",
                      type as "transaction_type!: String",
                      amount as "amount!: Decimal",
                      currency as "currency!: String",
                      category_id as "category_id: Uuid",
                      note as "note: String",
                      custodian_id as "custodian_id: Uuid",
                      custodian_to_id as "custodian_to_id: Uuid",
                      source as "source!: String",
                      external_id as "external_id: String",
                      status as "status!: String",
                      created_at as "created_at!: DateTime<Utc>",
                      updated_at as "updated_at!: DateTime<Utc>",
                      deleted_at as "deleted_at: DateTime<Utc>"
               FROM transactions
               WHERE id = ? AND owner_id = ? AND deleted_at IS NULL"#,
            id,
            owner_id,
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(map_read_error)?;

        row.map(Transaction::try_from).transpose()
    }

    async fn update(
        &self,
        owner_id: Uuid,
        transaction: &Transaction,
    ) -> Result<(), TransactionError> {
        let result = sqlx::query!(
            r#"UPDATE transactions
               SET date = ?, type = ?, amount = ?, currency = ?, category_id = ?,
                   note = ?, custodian_id = ?, custodian_to_id = ?, updated_at = ?
               WHERE id = ? AND owner_id = ? AND deleted_at IS NULL"#,
            transaction.date,
            transaction.transaction_type.as_str(),
            transaction.money.amount,
            transaction.money.currency.as_str(),
            transaction.category_id,
            transaction.note.as_deref(),
            transaction.custodian_id,
            transaction.custodian_to_id,
            transaction.updated_at,
            transaction.id,
            owner_id,
        )
        .execute(&self.pool)
        .await
        .map_err(map_write_error)?;

        if result.rows_affected() == 0 {
            return Err(TransactionError::NotFound);
        }
        Ok(())
    }

    async fn soft_delete(
        &self,
        owner_id: Uuid,
        id: Uuid,
        deleted_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Result<bool, TransactionError> {
        let result = sqlx::query!(
            r#"UPDATE transactions
               SET deleted_at = ?, updated_at = ?
               WHERE id = ? AND owner_id = ? AND deleted_at IS NULL"#,
            deleted_at,
            updated_at,
            id,
            owner_id,
        )
        .execute(&self.pool)
        .await
        .map_err(map_write_error)?;
        Ok(result.rows_affected() > 0)
    }

    async fn list(
        &self,
        owner_id: Uuid,
        filter: &TransactionFilter,
        page: PageRequest,
    ) -> Result<Vec<Transaction>, TransactionError> {
        let mut builder = QueryBuilder::<MySql>::new(SELECT_COLUMNS);
        push_filters(&mut builder, owner_id, filter);
        builder
            .push(" ORDER BY date DESC, id DESC LIMIT ")
            .push_bind(i64::from(page.limit))
            .push(" OFFSET ")
            .push_bind(page.offset());

        let rows = builder
            .build_query_as::<TransactionRow>()
            .fetch_all(&self.pool)
            .await
            .map_err(map_read_error)?;
        rows.into_iter().map(Transaction::try_from).collect()
    }

    async fn count(
        &self,
        owner_id: Uuid,
        filter: &TransactionFilter,
    ) -> Result<i64, TransactionError> {
        let mut builder =
            QueryBuilder::<MySql>::new("SELECT CAST(COUNT(*) AS SIGNED) FROM transactions");
        push_filters(&mut builder, owner_id, filter);
        builder
            .build_query_scalar::<i64>()
            .fetch_one(&self.pool)
            .await
            .map_err(map_read_error)
    }
}

fn push_filters(builder: &mut QueryBuilder<'_, MySql>, owner_id: Uuid, filter: &TransactionFilter) {
    builder
        .push(" WHERE owner_id = ")
        .push_bind(owner_id)
        .push(" AND deleted_at IS NULL");

    if let Some(from) = filter.from {
        builder.push(" AND date >= ").push_bind(from);
    }
    if let Some(to) = filter.to {
        builder.push(" AND date <= ").push_bind(to);
    }
    if let Some(category_id) = filter.category_id {
        builder.push(" AND category_id = ").push_bind(category_id);
    }
    if let Some(source) = filter.source {
        builder.push(" AND source = ").push_bind(source.as_str());
    }
    if let Some(transaction_type) = filter.transaction_type {
        builder
            .push(" AND type = ")
            .push_bind(transaction_type.as_str());
    }
    if let Some(q) = &filter.q {
        builder
            .push(" AND note LIKE ")
            .push_bind(like_pattern(q))
            .push(" ESCAPE '!'");
    }
}

fn like_pattern(raw: &str) -> String {
    let mut pattern = String::with_capacity(raw.len() + 2);
    pattern.push('%');
    for character in raw.chars() {
        if matches!(character, '!' | '%' | '_') {
            pattern.push('!');
        }
        pattern.push(character);
    }
    pattern.push('%');
    pattern
}

fn map_read_error(err: sqlx::Error) -> TransactionError {
    if matches!(err, sqlx::Error::RowNotFound) {
        return TransactionError::NotFound;
    }
    tracing::error!(error = %err, "transaction repository read error");
    TransactionError::Internal
}

fn map_write_error(err: sqlx::Error) -> TransactionError {
    if let Some(db_err) = err.as_database_error() {
        if db_err.is_unique_violation() {
            return TransactionError::DuplicateExternalId;
        }
        if db_err.is_foreign_key_violation() {
            return TransactionError::InvalidReference;
        }
        if db_err.is_check_violation() {
            return TransactionError::Validation(
                "transaction violates a database constraint".into(),
            );
        }
    }
    tracing::error!(error = %err, "transaction repository write error");
    TransactionError::Internal
}
