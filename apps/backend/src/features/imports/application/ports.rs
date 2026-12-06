use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::features::imports::domain::{
    CellGrid, DatasetKind, ExtractedRow, HeaderMapping, ImportBatch, ImportError, ImportRow,
    ImportRowStatus, ImportSourceKind, MappingProposal, MappingWarning, StagedCell, normalize_name,
};

#[async_trait]
pub trait ImportBatchRepository: Send + Sync {
    async fn create_batch(
        &self,
        batch: &ImportBatch,
        rows: &[ImportRow],
        cells: &[StagedCell],
    ) -> Result<(), ImportError>;

    async fn find_batch(
        &self,
        owner_id: Uuid,
        batch_id: Uuid,
    ) -> Result<Option<ImportBatch>, ImportError>;

    async fn find_pending_by_hash(
        &self,
        owner_id: Uuid,
        file_hash: &str,
    ) -> Result<Option<ImportBatch>, ImportError>;

    async fn list_batches(
        &self,
        owner_id: Uuid,
        status: Option<crate::features::imports::domain::ImportStatus>,
        cursor: Option<(DateTime<Utc>, Uuid)>,
        limit: u32,
    ) -> Result<Vec<ImportBatch>, ImportError>;

    async fn update_batch(&self, batch: &ImportBatch) -> Result<(), ImportError>;

    async fn find_rows(
        &self,
        owner_id: Uuid,
        batch_id: Uuid,
    ) -> Result<Vec<ImportRow>, ImportError>;

    async fn replace_rows(
        &self,
        batch: &ImportBatch,
        rows: &[ImportRow],
    ) -> Result<(), ImportError>;

    async fn update_rows(&self, rows: &[ImportRow]) -> Result<(), ImportError>;

    async fn load_cells(
        &self,
        owner_id: Uuid,
        batch_id: Uuid,
    ) -> Result<Vec<StagedCell>, ImportError>;

    async fn clear_payloads_and_cells(
        &self,
        owner_id: Uuid,
        batch_id: Uuid,
    ) -> Result<(), ImportError>;
}

#[async_trait]
pub trait DuplicateChecker: Send + Sync {
    async fn existing_external_ids(
        &self,
        owner_id: Uuid,
        dataset: DatasetKind,
        external_ids: &[String],
    ) -> Result<std::collections::HashSet<String>, ImportError>;
}

#[derive(Debug, Clone)]
pub struct CatalogEntry {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, Default)]
pub struct CatalogSnapshot {
    pub categories: Vec<CatalogEntry>,
    pub custodians: Vec<CatalogEntry>,
    pub assets: Vec<CatalogEntry>,
}

impl CatalogSnapshot {
    pub fn has_category(&self, id: Uuid) -> bool {
        self.categories.iter().any(|entry| entry.id == id)
    }

    pub fn category_id(&self, name: &str) -> Option<Uuid> {
        find_by_name(&self.categories, name)
    }

    pub fn custodian_id(&self, name: &str) -> Option<Uuid> {
        find_by_name(&self.custodians, name)
    }

    pub fn asset_id(&self, symbol: &str) -> Option<Uuid> {
        let wanted = symbol.trim().to_ascii_uppercase();
        self.assets
            .iter()
            .find(|entry| entry.name.trim().to_ascii_uppercase() == wanted)
            .map(|entry| entry.id)
    }
}

fn find_by_name(entries: &[CatalogEntry], name: &str) -> Option<Uuid> {
    let wanted = normalize_name(name);
    if wanted.is_empty() {
        return None;
    }
    entries
        .iter()
        .find(|entry| {
            let candidate = normalize_name(&entry.name);
            candidate == wanted || candidate == normalize_custodian_alias(&wanted)
        })
        .map(|entry| entry.id)
}

/// Catalog names in the workbook use friendly aliases (`Phantom wallet`,
/// `Bitso (Nvio)`). Matching stays deterministic and case-insensitive.
fn normalize_custodian_alias(normalized: &str) -> String {
    normalized
        .replace("wallet", "")
        .replace("nvio", "")
        .replace("exchange", "")
}

#[async_trait]
pub trait CatalogReader: Send + Sync {
    async fn snapshot(&self) -> Result<CatalogSnapshot, ImportError>;
}

pub trait CsvParser: Send + Sync {
    fn parse(&self, bytes: &[u8], dataset: DatasetKind) -> Result<CellGrid, ImportError>;
}

#[async_trait]
pub trait HeaderMapper: Send + Sync {
    async fn propose(
        &self,
        dataset: DatasetKind,
        header_row: u32,
        headers: &[String],
    ) -> Result<MappingProposal, ImportError>;
}

pub trait RowExtractor: Send + Sync {
    fn extract(
        &self,
        dataset: DatasetKind,
        source_kind: ImportSourceKind,
        grid: &CellGrid,
        mapping: &HeaderMapping,
    ) -> Vec<ExtractedRow>;
}

pub trait Clock: Send + Sync {
    fn now(&self) -> DateTime<Utc>;
}

#[derive(Debug, Clone)]
pub struct AuditEvent {
    pub actor_id: Uuid,
    pub action: &'static str,
    pub batch_id: Uuid,
    pub total_rows: u32,
    pub result: &'static str,
}

pub trait AuditSink: Send + Sync {
    fn record(&self, event: AuditEvent);
}

#[derive(Debug, Clone, Default)]
pub struct MappingUpdate {
    pub header_row: Option<u32>,
    pub mapping: HeaderMapping,
    pub warnings: Vec<MappingWarning>,
}

pub const DEFAULT_PAGE_LIMIT: u32 = 20;
pub const MAX_PAGE_LIMIT: u32 = 100;
pub const DEFAULT_ROW_LIMIT: u32 = 200;
pub const MAX_ROW_LIMIT: u32 = 1_000;
pub const MAX_BULK_ROWS: usize = 1_000;

#[derive(Debug, Clone, Default)]
pub struct RowQuery {
    pub status: Option<ImportRowStatus>,
    pub q: Option<String>,
    pub cursor: Option<u32>,
    pub limit: u32,
}
