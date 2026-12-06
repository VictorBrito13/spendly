use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, MySql, MySqlPool, QueryBuilder};
use std::collections::{BTreeMap, HashSet};
use uuid::Uuid;

use crate::features::imports::application::ports::{
    CatalogEntry, CatalogReader, CatalogSnapshot, DuplicateChecker, ImportBatchRepository,
};
use crate::features::imports::domain::{
    CanonicalField, DatasetKind, HeaderMapping, ImportBatch, ImportError, ImportRow,
    ImportRowPayload, ImportRowStatus, ImportSourceKind, ImportStatus, InvestmentKind,
    InvestmentPayload, MappingSource, MappingWarning, RowKind, SourceColumn, StagedCell,
    TransactionKind, TransactionPayload,
};
use crate::shared::domain::money::{Currency, Money};

fn map_db_error(error: sqlx::Error) -> ImportError {
    if let sqlx::Error::RowNotFound = error {
        return ImportError::NotFound;
    }
    tracing::error!(error = %error, "import repository error");
    ImportError::Internal
}

fn to_json<T: Serialize>(value: &T) -> Result<String, ImportError> {
    serde_json::to_string(value).map_err(|error| {
        tracing::error!(error = %error, "import json serialization failed");
        ImportError::Internal
    })
}

fn from_json<T: for<'de> Deserialize<'de>>(value: &str) -> Result<T, ImportError> {
    serde_json::from_str(value).map_err(|error| {
        tracing::error!(error = %error, "import json deserialization failed");
        ImportError::Internal
    })
}

pub struct MySqlImportRepository {
    pool: MySqlPool,
}

impl MySqlImportRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[derive(FromRow)]
struct BatchRow {
    id: Uuid,
    owner_id: Uuid,
    filename: String,
    source_kind: String,
    dataset_kind: String,
    file_hash: String,
    header_row: i32,
    header_mapping: String,
    mapping_source: String,
    status: String,
    total_rows: i32,
    imported_rows: i32,
    duplicate_rows: i32,
    rejected_rows: i32,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    confirmed_at: Option<DateTime<Utc>>,
}

impl TryFrom<BatchRow> for ImportBatch {
    type Error = ImportError;

    fn try_from(row: BatchRow) -> Result<Self, Self::Error> {
        let source_kind = ImportSourceKind::parse(&row.source_kind).ok_or(ImportError::Internal)?;
        let dataset_kind = DatasetKind::parse(&row.dataset_kind).ok_or(ImportError::Internal)?;
        let mapping_source =
            MappingSource::parse(&row.mapping_source).ok_or(ImportError::Internal)?;
        let status = ImportStatus::parse(&row.status).ok_or(ImportError::Internal)?;
        let mapping = mapping_from_json(&row.header_mapping)?;
        Ok(Self {
            id: row.id,
            owner_id: row.owner_id,
            filename: row.filename,
            source_kind,
            dataset_kind,
            file_hash: row.file_hash,
            header_row: u32::try_from(row.header_row).map_err(|_| ImportError::Internal)?,
            mapping,
            mapping_source,
            status,
            total_rows: u32::try_from(row.total_rows).map_err(|_| ImportError::Internal)?,
            imported_rows: u32::try_from(row.imported_rows).map_err(|_| ImportError::Internal)?,
            duplicate_rows: u32::try_from(row.duplicate_rows).map_err(|_| ImportError::Internal)?,
            rejected_rows: u32::try_from(row.rejected_rows).map_err(|_| ImportError::Internal)?,
            created_at: row.created_at,
            updated_at: row.updated_at,
            confirmed_at: row.confirmed_at,
        })
    }
}

#[derive(FromRow)]
struct RowRow {
    id: Uuid,
    owner_id: Uuid,
    batch_id: Uuid,
    row_number: i32,
    kind: String,
    external_id: String,
    payload: String,
    validation_status: String,
    include_row: bool,
    category_id: Option<Uuid>,
    error_code: Option<String>,
    error_detail: Option<String>,
    target_transaction_id: Option<Uuid>,
    target_investment_op_id: Option<Uuid>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl TryFrom<RowRow> for ImportRow {
    type Error = ImportError;

    fn try_from(row: RowRow) -> Result<Self, Self::Error> {
        let kind = RowKind::parse(&row.kind).ok_or(ImportError::Internal)?;
        let status = ImportRowStatus::parse(&row.validation_status).ok_or(ImportError::Internal)?;
        let payload = payload_from_json(&row.payload, kind)?;
        if payload.kind() != kind {
            return Err(ImportError::Internal);
        }
        Ok(Self {
            id: row.id,
            owner_id: row.owner_id,
            batch_id: row.batch_id,
            row_number: u32::try_from(row.row_number).map_err(|_| ImportError::Internal)?,
            external_id: row.external_id,
            payload,
            status,
            include: row.include_row,
            category_id: row.category_id,
            error_code: row.error_code,
            error_detail: row.error_detail,
            target_transaction_id: row.target_transaction_id,
            target_investment_op_id: row.target_investment_op_id,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

const BATCH_SELECT: &str = "SELECT id, owner_id, filename, source_kind, dataset_kind, file_hash, \
    header_row, CAST(header_mapping AS CHAR) AS header_mapping, mapping_source, status, \
    total_rows, imported_rows, duplicate_rows, rejected_rows, created_at, updated_at, \
    confirmed_at FROM import_batches";

const ROW_SELECT: &str = "SELECT id, owner_id, batch_id, `row_number`, kind, external_id, \
    CAST(payload AS CHAR) AS payload, validation_status, include_row, category_id, \
    error_code, error_detail, target_transaction_id, target_investment_op_id, created_at, \
    updated_at FROM import_rows";

#[async_trait]
impl ImportBatchRepository for MySqlImportRepository {
    async fn create_batch(
        &self,
        batch: &ImportBatch,
        rows: &[ImportRow],
        cells: &[StagedCell],
    ) -> Result<(), ImportError> {
        let mut tx = self.pool.begin().await.map_err(map_db_error)?;
        sqlx::query(
            "INSERT INTO import_batches (id, owner_id, filename, source_kind, dataset_kind, \
             file_hash, header_row, header_mapping, mapping_source, status, total_rows, \
             imported_rows, duplicate_rows, rejected_rows, created_at, updated_at, confirmed_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(batch.id)
        .bind(batch.owner_id)
        .bind(&batch.filename)
        .bind(batch.source_kind.as_str())
        .bind(batch.dataset_kind.as_str())
        .bind(&batch.file_hash)
        .bind(i32::try_from(batch.header_row).unwrap_or(i32::MAX))
        .bind(mapping_to_json(&batch.mapping)?)
        .bind(batch.mapping_source.as_str())
        .bind(batch.status.as_str())
        .bind(i32::try_from(batch.total_rows).unwrap_or(i32::MAX))
        .bind(i32::try_from(batch.imported_rows).unwrap_or(i32::MAX))
        .bind(i32::try_from(batch.duplicate_rows).unwrap_or(i32::MAX))
        .bind(i32::try_from(batch.rejected_rows).unwrap_or(i32::MAX))
        .bind(batch.created_at)
        .bind(batch.updated_at)
        .bind(batch.confirmed_at)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        for row in rows {
            insert_row(&mut tx, row).await?;
        }
        for cell in cells {
            sqlx::query(
                "INSERT INTO import_cells (batch_id, `row_number`, owner_id, cells) \
                 VALUES (?, ?, ?, ?)",
            )
            .bind(batch.id)
            .bind(i32::try_from(cell.row_number).unwrap_or(i32::MAX))
            .bind(batch.owner_id)
            .bind(to_json(&cell.cells)?)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        }
        tx.commit().await.map_err(map_db_error)?;
        Ok(())
    }

    async fn find_batch(
        &self,
        owner_id: Uuid,
        batch_id: Uuid,
    ) -> Result<Option<ImportBatch>, ImportError> {
        let sql = format!("{BATCH_SELECT} WHERE owner_id = ? AND id = ?");
        let row = sqlx::query_as::<_, BatchRow>(&sql)
            .bind(owner_id)
            .bind(batch_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(map_db_error)?;
        row.map(ImportBatch::try_from).transpose()
    }

    async fn find_pending_by_hash(
        &self,
        owner_id: Uuid,
        file_hash: &str,
    ) -> Result<Option<ImportBatch>, ImportError> {
        let sql = format!(
            "{BATCH_SELECT} WHERE owner_id = ? AND file_hash = ? AND status = 'pending_review' LIMIT 1"
        );
        let row = sqlx::query_as::<_, BatchRow>(&sql)
            .bind(owner_id)
            .bind(file_hash)
            .fetch_optional(&self.pool)
            .await
            .map_err(map_db_error)?;
        row.map(ImportBatch::try_from).transpose()
    }

    async fn list_batches(
        &self,
        owner_id: Uuid,
        status: Option<ImportStatus>,
        cursor: Option<(DateTime<Utc>, Uuid)>,
        limit: u32,
    ) -> Result<Vec<ImportBatch>, ImportError> {
        let mut builder: QueryBuilder<MySql> = QueryBuilder::new(BATCH_SELECT);
        builder.push(" WHERE owner_id = ").push_bind(owner_id);
        if let Some(status) = status {
            builder.push(" AND status = ").push_bind(status.as_str());
        }
        if let Some((created_at, id)) = cursor {
            builder
                .push(" AND (created_at < ")
                .push_bind(created_at)
                .push(" OR (created_at = ")
                .push_bind(created_at)
                .push(" AND id < ")
                .push_bind(id)
                .push("))");
        }
        builder
            .push(" ORDER BY created_at DESC, id DESC LIMIT ")
            .push_bind(i64::from(limit));
        let rows = builder
            .build_query_as::<BatchRow>()
            .fetch_all(&self.pool)
            .await
            .map_err(map_db_error)?;
        rows.into_iter().map(ImportBatch::try_from).collect()
    }

    async fn update_batch(&self, batch: &ImportBatch) -> Result<(), ImportError> {
        sqlx::query(
            "UPDATE import_batches SET filename = ?, header_row = ?, header_mapping = ?, \
             mapping_source = ?, status = ?, total_rows = ?, imported_rows = ?, \
             duplicate_rows = ?, rejected_rows = ?, updated_at = ?, confirmed_at = ? \
             WHERE owner_id = ? AND id = ?",
        )
        .bind(&batch.filename)
        .bind(i32::try_from(batch.header_row).unwrap_or(i32::MAX))
        .bind(mapping_to_json(&batch.mapping)?)
        .bind(batch.mapping_source.as_str())
        .bind(batch.status.as_str())
        .bind(i32::try_from(batch.total_rows).unwrap_or(i32::MAX))
        .bind(i32::try_from(batch.imported_rows).unwrap_or(i32::MAX))
        .bind(i32::try_from(batch.duplicate_rows).unwrap_or(i32::MAX))
        .bind(i32::try_from(batch.rejected_rows).unwrap_or(i32::MAX))
        .bind(batch.updated_at)
        .bind(batch.confirmed_at)
        .bind(batch.owner_id)
        .bind(batch.id)
        .execute(&self.pool)
        .await
        .map_err(map_db_error)?;
        Ok(())
    }

    async fn find_rows(
        &self,
        owner_id: Uuid,
        batch_id: Uuid,
    ) -> Result<Vec<ImportRow>, ImportError> {
        let sql = format!("{ROW_SELECT} WHERE owner_id = ? AND batch_id = ? ORDER BY `row_number`");
        let rows = sqlx::query_as::<_, RowRow>(&sql)
            .bind(owner_id)
            .bind(batch_id)
            .fetch_all(&self.pool)
            .await
            .map_err(map_db_error)?;
        rows.into_iter().map(ImportRow::try_from).collect()
    }

    async fn replace_rows(
        &self,
        batch: &ImportBatch,
        rows: &[ImportRow],
    ) -> Result<(), ImportError> {
        let mut tx = self.pool.begin().await.map_err(map_db_error)?;
        sqlx::query("DELETE FROM import_rows WHERE owner_id = ? AND batch_id = ?")
            .bind(batch.owner_id)
            .bind(batch.id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        for row in rows {
            insert_row(&mut tx, row).await?;
        }
        sqlx::query(
            "UPDATE import_batches SET header_row = ?, header_mapping = ?, mapping_source = ?, \
             status = ?, total_rows = ?, imported_rows = ?, duplicate_rows = ?, \
             rejected_rows = ?, updated_at = ?, confirmed_at = ? WHERE owner_id = ? AND id = ?",
        )
        .bind(i32::try_from(batch.header_row).unwrap_or(i32::MAX))
        .bind(mapping_to_json(&batch.mapping)?)
        .bind(batch.mapping_source.as_str())
        .bind(batch.status.as_str())
        .bind(i32::try_from(batch.total_rows).unwrap_or(i32::MAX))
        .bind(i32::try_from(batch.imported_rows).unwrap_or(i32::MAX))
        .bind(i32::try_from(batch.duplicate_rows).unwrap_or(i32::MAX))
        .bind(i32::try_from(batch.rejected_rows).unwrap_or(i32::MAX))
        .bind(batch.updated_at)
        .bind(batch.confirmed_at)
        .bind(batch.owner_id)
        .bind(batch.id)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;
        tx.commit().await.map_err(map_db_error)?;
        Ok(())
    }

    async fn update_rows(&self, rows: &[ImportRow]) -> Result<(), ImportError> {
        if rows.is_empty() {
            return Ok(());
        }
        let mut tx = self.pool.begin().await.map_err(map_db_error)?;
        for row in rows {
            sqlx::query(
                "UPDATE import_rows SET payload = ?, validation_status = ?, include_row = ?, \
                 category_id = ?, error_code = ?, error_detail = ?, \
                 target_transaction_id = ?, target_investment_op_id = ?, updated_at = ? \
                 WHERE owner_id = ? AND batch_id = ? AND id = ?",
            )
            .bind(payload_to_json(&row.payload)?)
            .bind(row.status.as_str())
            .bind(row.include)
            .bind(row.category_id)
            .bind(&row.error_code)
            .bind(&row.error_detail)
            .bind(row.target_transaction_id)
            .bind(row.target_investment_op_id)
            .bind(row.updated_at)
            .bind(row.owner_id)
            .bind(row.batch_id)
            .bind(row.id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        }
        tx.commit().await.map_err(map_db_error)?;
        Ok(())
    }

    async fn load_cells(
        &self,
        owner_id: Uuid,
        batch_id: Uuid,
    ) -> Result<Vec<StagedCell>, ImportError> {
        #[derive(FromRow)]
        struct CellRow {
            row_number: i32,
            cells: String,
        }
        let rows = sqlx::query_as::<_, CellRow>(
            "SELECT `row_number`, CAST(cells AS CHAR) AS cells FROM import_cells \
             WHERE owner_id = ? AND batch_id = ? ORDER BY `row_number`",
        )
        .bind(owner_id)
        .bind(batch_id)
        .fetch_all(&self.pool)
        .await
        .map_err(map_db_error)?;
        rows.into_iter()
            .map(|row| {
                Ok(StagedCell {
                    row_number: u32::try_from(row.row_number).map_err(|_| ImportError::Internal)?,
                    cells: from_json(&row.cells)?,
                })
            })
            .collect()
    }

    async fn clear_payloads_and_cells(
        &self,
        owner_id: Uuid,
        batch_id: Uuid,
    ) -> Result<(), ImportError> {
        let mut tx = self.pool.begin().await.map_err(map_db_error)?;
        sqlx::query("UPDATE import_rows SET payload = '{}' WHERE owner_id = ? AND batch_id = ?")
            .bind(owner_id)
            .bind(batch_id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        sqlx::query("DELETE FROM import_cells WHERE owner_id = ? AND batch_id = ?")
            .bind(owner_id)
            .bind(batch_id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        tx.commit().await.map_err(map_db_error)?;
        Ok(())
    }
}

async fn insert_row(
    tx: &mut sqlx::Transaction<'_, MySql>,
    row: &ImportRow,
) -> Result<(), ImportError> {
    sqlx::query(
        "INSERT INTO import_rows (id, owner_id, batch_id, `row_number`, kind, external_id, \
         payload, validation_status, include_row, category_id, error_code, error_detail, \
         target_transaction_id, target_investment_op_id, created_at, updated_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(row.id)
    .bind(row.owner_id)
    .bind(row.batch_id)
    .bind(i32::try_from(row.row_number).unwrap_or(i32::MAX))
    .bind(row.kind().as_str())
    .bind(&row.external_id)
    .bind(payload_to_json(&row.payload)?)
    .bind(row.status.as_str())
    .bind(row.include)
    .bind(row.category_id)
    .bind(&row.error_code)
    .bind(&row.error_detail)
    .bind(row.target_transaction_id)
    .bind(row.target_investment_op_id)
    .bind(row.created_at)
    .bind(row.updated_at)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    Ok(())
}

#[async_trait]
impl DuplicateChecker for MySqlImportRepository {
    async fn existing_external_ids(
        &self,
        owner_id: Uuid,
        dataset: DatasetKind,
        external_ids: &[String],
    ) -> Result<HashSet<String>, ImportError> {
        if external_ids.is_empty() {
            return Ok(HashSet::new());
        }
        let table = match dataset {
            DatasetKind::Transactions => "transactions",
            DatasetKind::Investments => "investment_ops",
        };
        let mut builder: QueryBuilder<MySql> =
            QueryBuilder::new(format!("SELECT external_id FROM {table} WHERE owner_id = "));
        builder.push_bind(owner_id);
        builder.push(" AND source = 'import' AND external_id IN (");
        let mut separated = builder.separated(", ");
        for external_id in external_ids {
            separated.push_bind(external_id);
        }
        separated.push_unseparated(")");
        let rows = builder
            .build_query_scalar::<String>()
            .fetch_all(&self.pool)
            .await
            .map_err(map_db_error)?;
        Ok(rows.into_iter().collect())
    }
}

pub struct MySqlCatalogReader {
    pool: MySqlPool,
}

impl MySqlCatalogReader {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[derive(FromRow)]
struct CatalogRow {
    id: Uuid,
    name: String,
}

#[async_trait]
impl CatalogReader for MySqlCatalogReader {
    async fn snapshot(&self) -> Result<CatalogSnapshot, ImportError> {
        let categories: Vec<CatalogRow> =
            sqlx::query_as("SELECT id, name FROM categories ORDER BY name")
                .fetch_all(&self.pool)
                .await
                .map_err(map_db_error)?;
        let custodians: Vec<CatalogRow> =
            sqlx::query_as("SELECT id, name FROM custodians ORDER BY name")
                .fetch_all(&self.pool)
                .await
                .map_err(map_db_error)?;
        let assets: Vec<CatalogRow> =
            sqlx::query_as("SELECT id, symbol AS name FROM assets ORDER BY symbol")
                .fetch_all(&self.pool)
                .await
                .map_err(map_db_error)?;
        Ok(CatalogSnapshot {
            categories: categories.into_iter().map(to_entry).collect(),
            custodians: custodians.into_iter().map(to_entry).collect(),
            assets: assets.into_iter().map(to_entry).collect(),
        })
    }
}

fn to_entry(row: CatalogRow) -> CatalogEntry {
    CatalogEntry {
        id: row.id,
        name: row.name,
    }
}

#[derive(Serialize, Deserialize)]
struct MappingJson {
    fields: BTreeMap<String, SourceColumnJson>,
    #[serde(default)]
    warnings: Vec<WarningJson>,
}

#[derive(Serialize, Deserialize)]
struct SourceColumnJson {
    header: String,
    index: u16,
    #[serde(default)]
    confidence: Option<Decimal>,
}

#[derive(Serialize, Deserialize)]
struct WarningJson {
    code: String,
    detail: String,
}

fn mapping_to_json(mapping: &HeaderMapping) -> Result<String, ImportError> {
    let fields = mapping
        .fields
        .iter()
        .map(|(field, column)| {
            (
                field.as_str().to_string(),
                SourceColumnJson {
                    header: column.header.clone(),
                    index: column.index,
                    confidence: column.confidence,
                },
            )
        })
        .collect();
    let warnings = mapping
        .warnings
        .iter()
        .map(|warning| WarningJson {
            code: warning.code.clone(),
            detail: warning.detail.clone(),
        })
        .collect();
    to_json(&MappingJson { fields, warnings })
}

fn mapping_from_json(value: &str) -> Result<HeaderMapping, ImportError> {
    let json: MappingJson = from_json(value)?;
    let mut fields = BTreeMap::new();
    for (field, column) in json.fields {
        let field = CanonicalField::parse(&field).ok_or(ImportError::Internal)?;
        fields.insert(
            field,
            SourceColumn {
                header: column.header,
                index: column.index,
                confidence: column.confidence,
            },
        );
    }
    Ok(HeaderMapping {
        fields,
        warnings: json
            .warnings
            .into_iter()
            .map(|warning| MappingWarning {
                code: warning.code,
                detail: warning.detail,
            })
            .collect(),
    })
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "payload_kind", rename_all = "snake_case")]
enum PayloadJson {
    Transaction(TransactionPayloadJson),
    Investment(InvestmentPayloadJson),
}

#[derive(Serialize, Deserialize)]
struct TransactionPayloadJson {
    #[serde(default)]
    date: Option<NaiveDate>,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    amount: Option<Money>,
    #[serde(default)]
    note: Option<String>,
    #[serde(default)]
    category_id: Option<Uuid>,
    #[serde(default)]
    category_name: Option<String>,
    #[serde(default)]
    custodian_id: Option<Uuid>,
    #[serde(default)]
    custodian_name: Option<String>,
    #[serde(default)]
    custodian_to_id: Option<Uuid>,
    #[serde(default)]
    custodian_to_name: Option<String>,
    #[serde(default)]
    warnings: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct InvestmentPayloadJson {
    #[serde(default)]
    date: Option<NaiveDate>,
    #[serde(default)]
    asset_id: Option<Uuid>,
    #[serde(default)]
    asset_symbol: Option<String>,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    quantity: Option<Decimal>,
    #[serde(default)]
    fiat_amount: Option<Money>,
    #[serde(default)]
    price_usd: Option<Money>,
    #[serde(default = "default_fee_usd")]
    fee_usd: Money,
    #[serde(default)]
    custodian_id: Option<Uuid>,
    #[serde(default)]
    custodian_name: Option<String>,
    #[serde(default)]
    custodian_to_id: Option<Uuid>,
    #[serde(default)]
    custodian_to_name: Option<String>,
    #[serde(default)]
    conversion_id: Option<Uuid>,
    #[serde(default)]
    note: Option<String>,
    #[serde(default)]
    warnings: Vec<String>,
}

fn payload_to_json(payload: &ImportRowPayload) -> Result<String, ImportError> {
    let json = match payload {
        ImportRowPayload::Transaction(fields) => PayloadJson::Transaction(TransactionPayloadJson {
            date: fields.date,
            kind: fields.kind.map(|kind| kind.as_str().to_string()),
            amount: fields.amount.clone(),
            note: fields.note.clone(),
            category_id: fields.category_id,
            category_name: fields.category_name.clone(),
            custodian_id: fields.custodian_id,
            custodian_name: fields.custodian_name.clone(),
            custodian_to_id: fields.custodian_to_id,
            custodian_to_name: fields.custodian_to_name.clone(),
            warnings: fields.warnings.clone(),
        }),
        ImportRowPayload::Investment(fields) => PayloadJson::Investment(InvestmentPayloadJson {
            date: fields.date,
            asset_id: fields.asset_id,
            asset_symbol: fields.asset_symbol.clone(),
            kind: fields.kind.map(|kind| kind.as_str().to_string()),
            quantity: fields.quantity,
            fiat_amount: fields.fiat_amount.clone(),
            price_usd: fields.price_usd.clone(),
            fee_usd: fields.fee_usd.clone(),
            custodian_id: fields.custodian_id,
            custodian_name: fields.custodian_name.clone(),
            custodian_to_id: fields.custodian_to_id,
            custodian_to_name: fields.custodian_to_name.clone(),
            conversion_id: fields.conversion_id,
            note: fields.note.clone(),
            warnings: fields.warnings.clone(),
        }),
    };
    to_json(&json)
}

fn default_fee_usd() -> Money {
    Money::zero(Currency::Usd)
}

fn payload_from_json(value: &str, kind: RowKind) -> Result<ImportRowPayload, ImportError> {
    let probe: serde_json::Value = from_json(value)?;
    if probe
        .as_object()
        .is_none_or(|object| !object.contains_key("payload_kind"))
    {
        return Ok(match kind {
            RowKind::Transaction => ImportRowPayload::Transaction(TransactionPayload::default()),
            RowKind::Investment => ImportRowPayload::Investment(InvestmentPayload {
                fee_usd: Money::zero(Currency::Usd),
                ..InvestmentPayload::default()
            }),
        });
    }
    let json: PayloadJson = from_json(value)?;
    Ok(match json {
        PayloadJson::Transaction(fields) => ImportRowPayload::Transaction(TransactionPayload {
            date: fields.date,
            kind: fields.kind.as_deref().and_then(parse_transaction_kind),
            amount: fields.amount,
            note: fields.note,
            category_id: fields.category_id,
            category_name: fields.category_name,
            custodian_id: fields.custodian_id,
            custodian_name: fields.custodian_name,
            custodian_to_id: fields.custodian_to_id,
            custodian_to_name: fields.custodian_to_name,
            warnings: fields.warnings,
        }),
        PayloadJson::Investment(fields) => ImportRowPayload::Investment(InvestmentPayload {
            date: fields.date,
            asset_id: fields.asset_id,
            asset_symbol: fields.asset_symbol,
            kind: fields.kind.as_deref().and_then(parse_investment_kind),
            quantity: fields.quantity,
            fiat_amount: fields.fiat_amount,
            price_usd: fields.price_usd,
            fee_usd: fields.fee_usd,
            custodian_id: fields.custodian_id,
            custodian_name: fields.custodian_name,
            custodian_to_id: fields.custodian_to_id,
            custodian_to_name: fields.custodian_to_name,
            conversion_id: fields.conversion_id,
            note: fields.note,
            warnings: fields.warnings,
        }),
    })
}

fn parse_transaction_kind(value: &str) -> Option<TransactionKind> {
    match value {
        "income" => Some(TransactionKind::Income),
        "expense" => Some(TransactionKind::Expense),
        "transfer" => Some(TransactionKind::Transfer),
        _ => None,
    }
}

fn parse_investment_kind(value: &str) -> Option<InvestmentKind> {
    match value {
        "buy" => Some(InvestmentKind::Buy),
        "sell" => Some(InvestmentKind::Sell),
        "transfer" => Some(InvestmentKind::Transfer),
        "bonus" => Some(InvestmentKind::Bonus),
        "yield" => Some(InvestmentKind::Yield),
        "adjustment" => Some(InvestmentKind::Adjustment),
        "conversion_in" => Some(InvestmentKind::ConversionIn),
        "conversion_out" => Some(InvestmentKind::ConversionOut),
        _ => None,
    }
}
