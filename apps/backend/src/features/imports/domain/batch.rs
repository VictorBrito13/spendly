use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::mapping::{HeaderMapping, MappingSource};
use super::row::ImportRow;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportSourceKind {
    SheetsExport,
    SourceCsv,
}

impl ImportSourceKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SheetsExport => "sheets_export",
            Self::SourceCsv => "source_csv",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "sheets_export" => Some(Self::SheetsExport),
            "source_csv" => Some(Self::SourceCsv),
            _ => None,
        }
    }

    /// `sheets_export` keeps the workbook's month-first date convention; a
    /// generic source CSV is parsed day-first.
    pub const fn month_first_dates(self) -> bool {
        matches!(self, Self::SheetsExport)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DatasetKind {
    Transactions,
    Investments,
}

impl DatasetKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Transactions => "transactions",
            Self::Investments => "investments",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "transactions" => Some(Self::Transactions),
            "investments" => Some(Self::Investments),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportStatus {
    PendingReview,
    Confirmed,
    Cancelled,
    Failed,
}

impl ImportStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PendingReview => "pending_review",
            Self::Confirmed => "confirmed",
            Self::Cancelled => "cancelled",
            Self::Failed => "failed",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "pending_review" => Some(Self::PendingReview),
            "confirmed" => Some(Self::Confirmed),
            "cancelled" => Some(Self::Cancelled),
            "failed" => Some(Self::Failed),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ImportBatch {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub filename: String,
    pub source_kind: ImportSourceKind,
    pub dataset_kind: DatasetKind,
    pub file_hash: String,
    pub header_row: u32,
    pub mapping: HeaderMapping,
    pub mapping_source: MappingSource,
    pub status: ImportStatus,
    pub total_rows: u32,
    pub imported_rows: u32,
    pub duplicate_rows: u32,
    pub rejected_rows: u32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub confirmed_at: Option<DateTime<Utc>>,
}

impl ImportBatch {
    /// Batch counts are always derived from rows, never trusted from clients.
    pub fn recompute_counts(&mut self, rows: &[ImportRow]) {
        self.total_rows = u32::try_from(rows.len()).unwrap_or(u32::MAX);
        self.imported_rows = count(rows, |row| row.is_counted_imported());
        self.duplicate_rows = count(rows, |row| row.is_counted_duplicate());
        self.rejected_rows = count(rows, |row| row.is_counted_rejected());
    }

    pub fn is_pending(&self) -> bool {
        self.status == ImportStatus::PendingReview
    }
}

fn count(rows: &[ImportRow], predicate: impl Fn(&ImportRow) -> bool) -> u32 {
    u32::try_from(rows.iter().filter(|row| predicate(row)).count()).unwrap_or(u32::MAX)
}
