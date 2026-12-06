use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::features::imports::application::ports::{
    DEFAULT_PAGE_LIMIT, DEFAULT_ROW_LIMIT, MAX_PAGE_LIMIT, MAX_ROW_LIMIT,
};
use crate::features::imports::application::service::{
    ConfirmResult, ImportBatchDetail, ImportBatchPage, ImportRowStats,
};
use crate::features::imports::domain::{
    HeaderMapping, ImportBatch, ImportRow, ImportRowPayload, ImportRowStatus, SourceColumn,
};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListImportsQuery {
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub cursor: Option<Uuid>,
    #[serde(default)]
    pub limit: Option<u32>,
}

impl ListImportsQuery {
    pub fn limit(&self) -> u32 {
        self.limit
            .filter(|limit| *limit > 0)
            .unwrap_or(DEFAULT_PAGE_LIMIT)
            .min(MAX_PAGE_LIMIT)
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GetImportQuery {
    #[serde(default)]
    pub row_status: Option<String>,
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default)]
    pub row_cursor: Option<u32>,
    #[serde(default)]
    pub row_limit: Option<u32>,
}

impl GetImportQuery {
    pub fn limit(&self) -> u32 {
        self.row_limit
            .filter(|limit| *limit > 0)
            .unwrap_or(DEFAULT_ROW_LIMIT)
            .min(MAX_ROW_LIMIT)
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PatchMappingRequest {
    #[serde(default)]
    pub header_row: Option<u32>,
    pub mapping: BTreeMap<String, MappingColumnInput>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum MappingColumnInput {
    Header(String),
    Detailed {
        header: String,
        #[serde(default)]
        index: Option<u16>,
        #[serde(default, rename = "confidence")]
        _confidence: Option<serde_json::Value>,
    },
}

impl MappingColumnInput {
    pub fn header(&self) -> &str {
        match self {
            Self::Header(header) => header,
            Self::Detailed { header, .. } => header,
        }
    }

    pub fn index(&self) -> Option<u16> {
        match self {
            Self::Header(_) => None,
            Self::Detailed { index, .. } => *index,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PatchRowsRequest {
    pub row_ids: Vec<Uuid>,
    #[serde(default, deserialize_with = "deserialize_double_option")]
    pub category_id: Option<Option<Uuid>>,
    #[serde(default)]
    pub include: Option<bool>,
}

fn deserialize_double_option<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

#[derive(Debug, Serialize)]
pub struct ImportBatchResponse {
    pub id: Uuid,
    pub filename: String,
    pub source_kind: String,
    pub dataset_kind: String,
    pub status: String,
    pub total_rows: u32,
    pub imported_rows: u32,
    pub duplicate_rows: u32,
    pub rejected_rows: u32,
    pub header_row: u32,
    pub mapping: BTreeMap<String, MappingColumnResponse>,
    pub mapping_source: String,
    pub mapping_warnings: Vec<MappingWarningResponse>,
    pub created_at: DateTime<Utc>,
    pub confirmed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct MappingColumnResponse {
    pub header: String,
    pub index: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidence: Option<Decimal>,
}

#[derive(Debug, Serialize)]
pub struct MappingWarningResponse {
    pub code: String,
    pub detail: String,
}

impl From<&ImportBatch> for ImportBatchResponse {
    fn from(batch: &ImportBatch) -> Self {
        Self {
            id: batch.id,
            filename: batch.filename.clone(),
            source_kind: batch.source_kind.as_str().to_string(),
            dataset_kind: batch.dataset_kind.as_str().to_string(),
            status: batch.status.as_str().to_string(),
            total_rows: batch.total_rows,
            imported_rows: batch.imported_rows,
            duplicate_rows: batch.duplicate_rows,
            rejected_rows: batch.rejected_rows,
            header_row: batch.header_row,
            mapping: mapping_response(&batch.mapping),
            mapping_source: batch.mapping_source.as_str().to_string(),
            mapping_warnings: batch
                .mapping
                .warnings
                .iter()
                .map(|warning| MappingWarningResponse {
                    code: warning.code.clone(),
                    detail: warning.detail.clone(),
                })
                .collect(),
            created_at: batch.created_at,
            confirmed_at: batch.confirmed_at,
        }
    }
}

fn mapping_response(mapping: &HeaderMapping) -> BTreeMap<String, MappingColumnResponse> {
    mapping
        .fields
        .iter()
        .map(|(field, column)| {
            (
                field.as_str().to_string(),
                MappingColumnResponse {
                    header: column.header.clone(),
                    index: column.index,
                    confidence: column.confidence,
                },
            )
        })
        .collect()
}

pub fn mapping_from_response(
    mapping: &BTreeMap<String, MappingColumnInput>,
    headers: &[String],
) -> Result<HeaderMapping, crate::features::imports::domain::ImportError> {
    let mut fields = std::collections::BTreeMap::new();
    let mut used = std::collections::HashSet::new();
    for (field, input) in mapping {
        let field =
            crate::features::imports::domain::CanonicalField::parse(field).ok_or_else(|| {
                crate::features::imports::domain::ImportError::Parse {
                    code: "invalid_mapping",
                    detail: format!("unknown canonical field: {field}"),
                }
            })?;
        let index = match input.index() {
            Some(index) => usize::from(index),
            None => {
                let wanted = input.header().trim();
                let matches: Vec<usize> = headers
                    .iter()
                    .enumerate()
                    .filter(|(_, header)| header.trim() == wanted)
                    .map(|(index, _)| index)
                    .collect();
                match matches.as_slice() {
                    [index] => *index,
                    [] => {
                        return Err(crate::features::imports::domain::ImportError::Parse {
                            code: "invalid_mapping",
                            detail: format!("header not found: {wanted}"),
                        });
                    }
                    _ => {
                        return Err(crate::features::imports::domain::ImportError::Parse {
                            code: "invalid_mapping",
                            detail: format!("header is ambiguous: {wanted}"),
                        });
                    }
                }
            }
        };
        let header = headers.get(index).ok_or_else(|| {
            crate::features::imports::domain::ImportError::Parse {
                code: "invalid_mapping",
                detail: format!("column index {index} is out of range"),
            }
        })?;
        if header.trim() != input.header().trim() {
            return Err(crate::features::imports::domain::ImportError::Parse {
                code: "invalid_mapping",
                detail: format!("header at column {index} does not match"),
            });
        }
        if !used.insert(index) {
            return Err(crate::features::imports::domain::ImportError::Parse {
                code: "invalid_mapping",
                detail: format!("column {index} is assigned to more than one field"),
            });
        }
        fields.insert(
            field,
            SourceColumn {
                header: header.clone(),
                index: u16::try_from(index).unwrap_or(u16::MAX),
                confidence: None,
            },
        );
    }
    Ok(HeaderMapping {
        fields,
        warnings: Vec::new(),
    })
}

#[derive(Debug, Serialize)]
pub struct ImportHistoryResponse {
    pub items: Vec<ImportBatchResponse>,
    pub next_cursor: Option<Uuid>,
}

impl From<ImportBatchPage> for ImportHistoryResponse {
    fn from(page: ImportBatchPage) -> Self {
        Self {
            items: page.items.iter().map(ImportBatchResponse::from).collect(),
            next_cursor: page.next_cursor,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ImportDetailResponse {
    pub batch: ImportBatchResponse,
    pub rows: Vec<ImportRowResponse>,
    pub stats: ImportRowStatsResponse,
    pub next_cursor: Option<u32>,
    pub headers: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct ImportRowStatsResponse {
    pub new_rows: u32,
    pub invalid_rows: u32,
    pub included_rows: u32,
    pub skipped_rows: u32,
}

impl From<&ImportRowStats> for ImportRowStatsResponse {
    fn from(stats: &ImportRowStats) -> Self {
        Self {
            new_rows: stats.new_rows,
            invalid_rows: stats.invalid_rows,
            included_rows: stats.included_rows,
            skipped_rows: stats.skipped_rows,
        }
    }
}

impl From<ImportBatchDetail> for ImportDetailResponse {
    fn from(detail: ImportBatchDetail) -> Self {
        Self {
            stats: ImportRowStatsResponse::from(&detail.stats),
            batch: ImportBatchResponse::from(&detail.batch),
            rows: detail.rows.iter().map(ImportRowResponse::from).collect(),
            next_cursor: detail.next_cursor,
            headers: Vec::new(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ImportRowResponse {
    pub id: Uuid,
    pub row_number: u32,
    pub kind: String,
    pub status: String,
    pub include: bool,
    pub external_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<NaiveDate>,
    pub date_format_warning: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custodian_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custodian_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custodian_to_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_symbol: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub op_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_usd: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fee_usd: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_detail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_id: Option<Uuid>,
}

impl From<&ImportRow> for ImportRowResponse {
    fn from(row: &ImportRow) -> Self {
        let mut response = Self {
            id: row.id,
            row_number: row.row_number,
            kind: row.kind().as_str().to_string(),
            status: row.status.as_str().to_string(),
            include: row.include,
            external_id: row.external_id.clone(),
            date: row.payload.date(),
            date_format_warning: row
                .payload
                .warnings()
                .iter()
                .any(|warning| warning == "ambiguous_date"),
            transaction_type: None,
            amount: None,
            currency: None,
            note: row.payload.note().map(str::to_string),
            category_id: row.category_id,
            category_name: None,
            custodian_id: None,
            custodian_name: None,
            custodian_to_name: None,
            asset_symbol: None,
            op_type: None,
            quantity: None,
            price_usd: None,
            fee_usd: None,
            error_code: row.error_code.clone(),
            error_detail: row.error_detail.clone(),
            target_id: row.target_transaction_id.or(row.target_investment_op_id),
        };
        match &row.payload {
            ImportRowPayload::Transaction(fields) => {
                response.transaction_type = fields.kind.map(|kind| kind.as_str().to_string());
                response.amount = fields
                    .amount
                    .as_ref()
                    .map(|money| money.amount.normalize().to_string());
                response.currency = Some("MXN".to_string());
                response.category_name = fields.category_name.clone();
                response.custodian_id = fields.custodian_id;
                response.custodian_name = fields.custodian_name.clone();
                response.custodian_to_name = fields.custodian_to_name.clone();
            }
            ImportRowPayload::Investment(fields) => {
                response.asset_symbol = fields.asset_symbol.clone();
                response.op_type = fields.kind.map(|kind| kind.as_str().to_string());
                response.quantity = fields
                    .quantity
                    .map(|quantity| quantity.normalize().to_string());
                response.price_usd = fields
                    .price_usd
                    .as_ref()
                    .map(|money| money.amount.normalize().to_string());
                response.fee_usd = Some(fields.fee_usd.amount.normalize().to_string());
                response.custodian_id = fields.custodian_id;
                response.custodian_name = fields.custodian_name.clone();
                response.custodian_to_name = fields.custodian_to_name.clone();
            }
        }
        response
    }
}

pub fn row_status(raw: &str) -> Option<ImportRowStatus> {
    ImportRowStatus::parse(raw)
}

#[derive(Debug, Serialize)]
pub struct ConfirmImportResponse {
    #[serde(flatten)]
    pub batch: ImportBatchResponse,
    pub rejected: Vec<RejectedRowResponse>,
    pub skipped_duplicates: u32,
}

#[derive(Debug, Serialize)]
pub struct RejectedRowResponse {
    pub row_number: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
}

impl From<ConfirmResult> for ConfirmImportResponse {
    fn from(result: ConfirmResult) -> Self {
        Self {
            batch: ImportBatchResponse::from(&result.batch),
            rejected: result
                .rejected
                .into_iter()
                .map(|row| RejectedRowResponse {
                    row_number: row.row_number,
                    error_code: row.error_code,
                })
                .collect(),
            skipped_duplicates: result.skipped_duplicates,
        }
    }
}
