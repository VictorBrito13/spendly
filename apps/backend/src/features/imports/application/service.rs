use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::shared::application::ports::import_writer::{
    ImportWriteError, ImportedInvestmentOp, ImportedOpKind, ImportedTransaction,
    ImportedTransactionKind, InvestmentOpWriter, TransactionWriter,
};
use crate::shared::domain::money::Currency;
use crate::shared::request_id;

use super::ports::{
    AuditEvent, AuditSink, CatalogReader, CatalogSnapshot, Clock, CsvParser, DEFAULT_ROW_LIMIT,
    DuplicateChecker, HeaderMapper, ImportBatchRepository, MAX_BULK_ROWS, MAX_PAGE_LIMIT,
    MAX_ROW_LIMIT, MappingUpdate, RowExtractor, RowQuery,
};
use crate::features::imports::domain::{
    CellGrid, DatasetKind, ExtractedRow, ImportBatch, ImportError, ImportRow, ImportRowPayload,
    ImportRowStatus, ImportSourceKind, ImportStatus, InvestmentKind, InvestmentPayload,
    MappingSource, MappingWarning, RowIssue, RowKind, TransactionKind, TransactionPayload,
    classify_external_id, investment_base, normalize_whitespace, stable_external_id,
    transaction_base,
};

const DUPLICATE_EXTERNAL_ID: &str = "duplicate_external_id";
const NOT_INCLUDED: &str = "not_included";

#[derive(Debug, Clone)]
pub struct ImportBatchView {
    pub batch: ImportBatch,
}

impl ImportBatchView {
    pub fn mapping_warnings(&self) -> &[MappingWarning] {
        &self.batch.mapping.warnings
    }
}

#[derive(Debug, Clone)]
pub struct ImportBatchPage {
    pub items: Vec<ImportBatch>,
    pub next_cursor: Option<Uuid>,
}

#[derive(Debug, Clone, Default)]
pub struct ImportRowStats {
    pub new_rows: u32,
    pub invalid_rows: u32,
    pub included_rows: u32,
    pub skipped_rows: u32,
}

impl ImportRowStats {
    fn from_rows(rows: &[ImportRow]) -> Self {
        let count = |predicate: fn(&ImportRow) -> bool| {
            u32::try_from(rows.iter().filter(|row| predicate(row)).count()).unwrap_or(u32::MAX)
        };
        Self {
            new_rows: count(|row| row.status == ImportRowStatus::New),
            invalid_rows: count(|row| row.status == ImportRowStatus::Invalid),
            included_rows: count(|row| {
                matches!(
                    row.status,
                    ImportRowStatus::New | ImportRowStatus::Duplicate
                ) && row.include
            }),
            skipped_rows: count(|row| row.status == ImportRowStatus::Skipped),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ImportBatchDetail {
    pub batch: ImportBatch,
    pub rows: Vec<ImportRow>,
    pub stats: ImportRowStats,
    pub next_cursor: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct RejectedRow {
    pub row_number: u32,
    pub error_code: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ConfirmResult {
    pub batch: ImportBatch,
    pub rejected: Vec<RejectedRow>,
    pub skipped_duplicates: u32,
}

#[derive(Debug, Clone)]
pub struct UploadInput {
    pub filename: String,
    pub bytes: Vec<u8>,
    pub dataset_kind: DatasetKind,
    pub source_kind: ImportSourceKind,
}

#[derive(Debug, Clone)]
pub enum RowPatchOperation {
    Category(Option<Uuid>),
    Include(bool),
}

#[derive(Debug, Clone)]
pub struct RowPatch {
    pub row_ids: Vec<Uuid>,
    pub operation: RowPatchOperation,
}

pub struct ImportService {
    repository: Arc<dyn ImportBatchRepository>,
    duplicates: Arc<dyn DuplicateChecker>,
    catalogs: Arc<dyn CatalogReader>,
    parser: Arc<dyn CsvParser>,
    deterministic_mapper: Arc<dyn HeaderMapper>,
    ai_mapper: Option<Arc<dyn HeaderMapper>>,
    extractor: Arc<dyn RowExtractor>,
    transaction_writer: Arc<dyn TransactionWriter>,
    investment_writer: Arc<dyn InvestmentOpWriter>,
    clock: Arc<dyn Clock>,
    audit: Arc<dyn AuditSink>,
}

impl ImportService {
    #[expect(
        clippy::too_many_arguments,
        reason = "explicit ports mirror the feature's architecture"
    )]
    pub fn new(
        repository: Arc<dyn ImportBatchRepository>,
        duplicates: Arc<dyn DuplicateChecker>,
        catalogs: Arc<dyn CatalogReader>,
        parser: Arc<dyn CsvParser>,
        deterministic_mapper: Arc<dyn HeaderMapper>,
        ai_mapper: Option<Arc<dyn HeaderMapper>>,
        extractor: Arc<dyn RowExtractor>,
        transaction_writer: Arc<dyn TransactionWriter>,
        investment_writer: Arc<dyn InvestmentOpWriter>,
        clock: Arc<dyn Clock>,
        audit: Arc<dyn AuditSink>,
    ) -> Self {
        Self {
            repository,
            duplicates,
            catalogs,
            parser,
            deterministic_mapper,
            ai_mapper,
            extractor,
            transaction_writer,
            investment_writer,
            clock,
            audit,
        }
    }

    pub async fn upload_and_parse(
        &self,
        owner_id: Uuid,
        input: UploadInput,
    ) -> Result<ImportBatchView, ImportError> {
        if input.bytes.len() > crate::features::imports::domain::MAX_UPLOAD_BYTES {
            return Err(ImportError::FileTooLarge);
        }
        if looks_like_excel_or_zip(&input.bytes) {
            return Err(ImportError::UnsupportedFile);
        }
        let filename = sanitize_filename(&input.filename);
        if has_unsupported_extension(&filename) {
            return Err(ImportError::UnsupportedFile);
        }
        let file_hash = sha256_hex(&input.bytes);

        if let Some(existing) = self
            .repository
            .find_pending_by_hash(owner_id, &file_hash)
            .await?
        {
            return Err(ImportError::DuplicateBatch(existing.id));
        }

        let grid = self.parser.parse(&input.bytes, input.dataset_kind)?;
        if grid.headers.is_empty() {
            return Err(ImportError::Parse {
                code: "parse_error",
                detail: "no header row found".into(),
            });
        }

        let mut proposal = self
            .deterministic_mapper
            .propose(input.dataset_kind, grid.header_row, &grid.headers)
            .await?;
        let needs_ai = !proposal.mapping.is_complete(input.dataset_kind)
            || proposal
                .mapping
                .warnings
                .iter()
                .any(|warning| warning.code == "ambiguous_header");
        if needs_ai && let Some(ai) = &self.ai_mapper {
            match ai
                .propose(input.dataset_kind, grid.header_row, &grid.headers)
                .await
            {
                Ok(ai_proposal) => {
                    let had_deterministic = !proposal.mapping.fields.is_empty();
                    let mut ai_contributed = false;
                    for (field, column) in ai_proposal.mapping.fields {
                        if let std::collections::btree_map::Entry::Vacant(entry) =
                            proposal.mapping.fields.entry(field)
                        {
                            entry.insert(column);
                            ai_contributed = true;
                        }
                    }
                    if ai_contributed {
                        proposal.source = if had_deterministic {
                            MappingSource::Hybrid
                        } else {
                            MappingSource::Ai
                        };
                        if proposal.mapping.is_complete(input.dataset_kind) {
                            proposal
                                .mapping
                                .warnings
                                .retain(|warning| warning.code != "missing_required_field");
                        }
                    }
                    proposal.mapping.warnings.extend(ai_proposal.warnings);
                }
                Err(_) => proposal.mapping.warnings.push(MappingWarning::new(
                    "mapping_ai_failed",
                    "the AI header mapper was unavailable; deterministic mapping kept",
                )),
            }
        }
        proposal
            .mapping
            .validate_partial(input.dataset_kind, &grid.headers)?;

        let snapshot = self.catalogs.snapshot().await?;
        let extracted = self.extractor.extract(
            input.dataset_kind,
            input.source_kind,
            &grid,
            &proposal.mapping,
        );
        let now = self.clock.now();
        let batch_id = Uuid::new_v4();
        let rows = self
            .finalize_rows(
                owner_id,
                batch_id,
                input.source_kind,
                input.dataset_kind,
                extracted,
                &snapshot,
                now,
            )
            .await?;

        let mut batch = ImportBatch {
            id: batch_id,
            owner_id,
            filename,
            source_kind: input.source_kind,
            dataset_kind: input.dataset_kind,
            file_hash,
            header_row: grid.header_row,
            mapping: proposal.mapping,
            mapping_source: proposal.source,
            status: ImportStatus::PendingReview,
            total_rows: 0,
            imported_rows: 0,
            duplicate_rows: 0,
            rejected_rows: 0,
            created_at: now,
            updated_at: now,
            confirmed_at: None,
        };
        batch.recompute_counts(&rows);

        self.repository
            .create_batch(&batch, &rows, &grid.staged_cells())
            .await?;
        self.record(
            owner_id,
            "import.uploaded",
            batch.id,
            batch.total_rows,
            "success",
        );

        Ok(ImportBatchView { batch })
    }

    pub async fn list_history(
        &self,
        owner_id: Uuid,
        status: Option<ImportStatus>,
        cursor: Option<Uuid>,
        limit: Option<u32>,
    ) -> Result<ImportBatchPage, ImportError> {
        let limit = clamp_limit(limit, super::ports::DEFAULT_PAGE_LIMIT, MAX_PAGE_LIMIT);
        let cursor = match cursor {
            Some(id) => self
                .repository
                .find_batch(owner_id, id)
                .await?
                .map(|batch| (batch.created_at, batch.id)),
            None => None,
        };
        let mut items = self
            .repository
            .list_batches(owner_id, status, cursor, limit + 1)
            .await?;
        let next_cursor = if items.len() > limit as usize {
            items.truncate(limit as usize);
            items.last().map(|batch| batch.id)
        } else {
            None
        };
        Ok(ImportBatchPage { items, next_cursor })
    }

    pub async fn get_batch(
        &self,
        owner_id: Uuid,
        batch_id: Uuid,
        query: RowQuery,
    ) -> Result<ImportBatchDetail, ImportError> {
        let batch = self
            .repository
            .find_batch(owner_id, batch_id)
            .await?
            .ok_or(ImportError::NotFound)?;
        let mut rows = self.repository.find_rows(owner_id, batch_id).await?;
        let stats = ImportRowStats::from_rows(&rows);
        if let Some(status) = query.status {
            rows.retain(|row| row.status == status);
        }
        if let Some(q) = query.q.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
            let needle = q.to_lowercase();
            rows.retain(|row| row_matches(row, &needle));
        }
        if let Some(cursor) = query.cursor {
            rows.retain(|row| row.row_number > cursor);
        }
        rows.sort_by_key(|row| row.row_number);
        let limit = clamp_limit(Some(query.limit), DEFAULT_ROW_LIMIT, MAX_ROW_LIMIT) as usize;
        let next_cursor = if rows.len() > limit {
            rows.truncate(limit);
            rows.last().map(|row| row.row_number)
        } else {
            None
        };
        Ok(ImportBatchDetail {
            batch,
            rows,
            stats,
            next_cursor,
        })
    }

    /// Returns the batch and the header strings at `header_row` (or the batch's
    /// stored header row) so the HTTP adapter can resolve header names to
    /// column indexes for `PATCH /imports/{id}/mapping`.
    pub async fn mapping_headers(
        &self,
        owner_id: Uuid,
        batch_id: Uuid,
        header_row: Option<u32>,
    ) -> Result<(ImportBatch, Vec<String>), ImportError> {
        let batch = self
            .repository
            .find_batch(owner_id, batch_id)
            .await?
            .ok_or(ImportError::NotFound)?;
        if !batch.is_pending() {
            return Err(ImportError::InvalidState);
        }
        let cells = self.repository.load_cells(owner_id, batch_id).await?;
        let header_row = header_row.unwrap_or(batch.header_row);
        let grid = CellGrid::from_staged(header_row, cells).ok_or_else(|| ImportError::Parse {
            code: "invalid_mapping",
            detail: "header row is not present in the staged cells".into(),
        })?;
        Ok((batch, grid.headers))
    }

    pub async fn update_mapping(
        &self,
        owner_id: Uuid,
        batch_id: Uuid,
        update: MappingUpdate,
    ) -> Result<ImportBatchView, ImportError> {
        let mut batch = self
            .repository
            .find_batch(owner_id, batch_id)
            .await?
            .ok_or(ImportError::NotFound)?;
        if !batch.is_pending() {
            return Err(ImportError::InvalidState);
        }
        let cells = self.repository.load_cells(owner_id, batch_id).await?;
        if cells.is_empty() {
            return Err(ImportError::InvalidState);
        }
        let header_row = update.header_row.unwrap_or(batch.header_row);
        let grid = CellGrid::from_staged(header_row, cells).ok_or_else(|| ImportError::Parse {
            code: "invalid_mapping",
            detail: "header row is not present in the staged cells".into(),
        })?;
        update.mapping.validate(batch.dataset_kind, &grid.headers)?;

        let snapshot = self.catalogs.snapshot().await?;
        let extracted = self.extractor.extract(
            batch.dataset_kind,
            batch.source_kind,
            &grid,
            &update.mapping,
        );
        let now = self.clock.now();
        let rows = self
            .finalize_rows(
                owner_id,
                batch_id,
                batch.source_kind,
                batch.dataset_kind,
                extracted,
                &snapshot,
                now,
            )
            .await?;

        batch.header_row = header_row;
        batch.mapping = update.mapping;
        batch.mapping.warnings.extend(update.warnings);
        batch.mapping_source = MappingSource::Manual;
        batch.updated_at = now;
        batch.recompute_counts(&rows);

        self.repository.replace_rows(&batch, &rows).await?;
        self.record(
            owner_id,
            "import.mapping_updated",
            batch.id,
            batch.total_rows,
            "success",
        );
        Ok(ImportBatchView { batch })
    }

    pub async fn bulk_update_rows(
        &self,
        owner_id: Uuid,
        batch_id: Uuid,
        patch: RowPatch,
    ) -> Result<ImportBatchView, ImportError> {
        if patch.row_ids.is_empty() || patch.row_ids.len() > MAX_BULK_ROWS {
            return Err(ImportError::Validation(format!(
                "row_ids must contain between 1 and {MAX_BULK_ROWS} ids"
            )));
        }
        let mut batch = self
            .repository
            .find_batch(owner_id, batch_id)
            .await?
            .ok_or(ImportError::NotFound)?;
        if !batch.is_pending() {
            return Err(ImportError::InvalidState);
        }
        let mut rows = self.repository.find_rows(owner_id, batch_id).await?;
        let wanted: HashSet<Uuid> = patch.row_ids.iter().copied().collect();
        if wanted.len() != patch.row_ids.len() {
            return Err(ImportError::Validation("duplicate row ids".into()));
        }
        let found: HashSet<Uuid> = rows.iter().map(|row| row.id).collect();
        if !wanted.is_subset(&found) {
            return Err(ImportError::NotFound);
        }

        let snapshot = match &patch.operation {
            RowPatchOperation::Category(Some(_)) => Some(self.catalogs.snapshot().await?),
            _ => None,
        };
        let now = self.clock.now();
        let mut touched = Vec::new();
        for row in rows.iter_mut().filter(|row| wanted.contains(&row.id)) {
            match &patch.operation {
                RowPatchOperation::Category(category_id) => {
                    if row.kind() != RowKind::Transaction {
                        return Err(ImportError::InvalidRow(
                            "category can only be applied to transaction rows".into(),
                        ));
                    }
                    if let Some(category_id) = category_id
                        && !snapshot
                            .as_ref()
                            .is_some_and(|snapshot| snapshot.has_category(*category_id))
                    {
                        return Err(ImportError::InvalidReference("unknown category".into()));
                    }
                    row.category_id = *category_id;
                    if let ImportRowPayload::Transaction(payload) = &mut row.payload {
                        payload.category_id = *category_id;
                    }
                    if row.error_code.as_deref() == Some("unknown_category")
                        && category_id.is_some()
                    {
                        row.clear_issue();
                    }
                }
                RowPatchOperation::Include(include) => {
                    if *include
                        && !matches!(
                            row.status,
                            ImportRowStatus::New | ImportRowStatus::Duplicate
                        )
                    {
                        return Err(ImportError::InvalidRow(
                            "only new or duplicate rows can be included".into(),
                        ));
                    }
                    row.include = *include;
                }
            }
            row.updated_at = now;
            row.validate()?;
            touched.push(row.id);
        }

        self.recompute_duplicate_status(owner_id, batch.dataset_kind, &mut rows, &touched)
            .await?;
        batch.updated_at = now;
        batch.recompute_counts(&rows);
        let touched_rows: Vec<ImportRow> = rows
            .into_iter()
            .filter(|row| touched.contains(&row.id))
            .collect();
        self.repository.update_rows(&touched_rows).await?;
        self.repository.update_batch(&batch).await?;
        Ok(ImportBatchView { batch })
    }

    pub async fn confirm_import(
        &self,
        owner_id: Uuid,
        batch_id: Uuid,
    ) -> Result<ConfirmResult, ImportError> {
        let mut batch = self
            .repository
            .find_batch(owner_id, batch_id)
            .await?
            .ok_or(ImportError::NotFound)?;
        match batch.status {
            ImportStatus::Confirmed => return self.confirm_summary(owner_id, batch).await,
            ImportStatus::PendingReview => {}
            ImportStatus::Cancelled | ImportStatus::Failed => {
                return Err(ImportError::InvalidState);
            }
        }

        let mut rows = self.repository.find_rows(owner_id, batch_id).await?;
        let now = self.clock.now();
        for row in rows.iter_mut() {
            match row.status {
                ImportRowStatus::Imported
                | ImportRowStatus::Rejected
                | ImportRowStatus::Skipped => {
                    continue;
                }
                ImportRowStatus::Invalid => {
                    row.status = ImportRowStatus::Rejected;
                    row.include = false;
                }
                ImportRowStatus::Duplicate => {
                    if !row.include {
                        continue;
                    }
                    self.write_row(owner_id, row).await?;
                }
                ImportRowStatus::New => {
                    if !row.include {
                        row.status = ImportRowStatus::Skipped;
                        row.set_issue(NOT_INCLUDED, "row was excluded from the import");
                    } else {
                        self.write_row(owner_id, row).await?;
                    }
                }
            }
            row.updated_at = now;
            self.repository
                .update_rows(std::slice::from_ref(row))
                .await?;
        }

        batch.status = ImportStatus::Confirmed;
        batch.confirmed_at = Some(now);
        batch.updated_at = now;
        batch.recompute_counts(&rows);
        self.repository.update_batch(&batch).await?;
        self.repository
            .clear_payloads_and_cells(owner_id, batch_id)
            .await?;
        self.record(
            owner_id,
            "import.confirmed",
            batch.id,
            batch.imported_rows,
            "success",
        );

        let rejected = rows
            .iter()
            .filter(|row| row.status == ImportRowStatus::Rejected)
            .take(100)
            .map(|row| RejectedRow {
                row_number: row.row_number,
                error_code: row.error_code.clone(),
            })
            .collect();
        let skipped_duplicates =
            rows.iter().filter(|row| row.is_counted_duplicate()).count() as u32;
        Ok(ConfirmResult {
            batch,
            rejected,
            skipped_duplicates,
        })
    }

    async fn confirm_summary(
        &self,
        owner_id: Uuid,
        batch: ImportBatch,
    ) -> Result<ConfirmResult, ImportError> {
        let rows = self.repository.find_rows(owner_id, batch.id).await?;
        let rejected = rows
            .iter()
            .filter(|row| row.status == ImportRowStatus::Rejected)
            .take(100)
            .map(|row| RejectedRow {
                row_number: row.row_number,
                error_code: row.error_code.clone(),
            })
            .collect();
        let skipped_duplicates =
            rows.iter().filter(|row| row.is_counted_duplicate()).count() as u32;
        Ok(ConfirmResult {
            batch,
            rejected,
            skipped_duplicates,
        })
    }

    async fn write_row(&self, owner_id: Uuid, row: &mut ImportRow) -> Result<(), ImportError> {
        match (&row.payload, row.kind()) {
            (ImportRowPayload::Transaction(payload), RowKind::Transaction) => {
                let input = imported_transaction(payload, &row.external_id)?;
                let outcome = self
                    .transaction_writer
                    .create_imported(owner_id, input)
                    .await;
                apply_write_outcome(row, outcome.map(|written| written.id), |row, id| {
                    row.target_transaction_id = Some(id)
                });
            }
            (ImportRowPayload::Investment(payload), RowKind::Investment) => {
                let input = imported_investment(payload, &row.external_id)?;
                let outcome = self
                    .investment_writer
                    .create_imported(owner_id, input)
                    .await;
                apply_write_outcome(row, outcome.map(|written| written.id), |row, id| {
                    row.target_investment_op_id = Some(id)
                });
            }
            _ => {
                row.status = ImportRowStatus::Rejected;
                row.set_issue("invalid_row", "payload kind mismatch");
            }
        }
        Ok(())
    }

    pub async fn cancel_import(&self, owner_id: Uuid, batch_id: Uuid) -> Result<(), ImportError> {
        let mut batch = self
            .repository
            .find_batch(owner_id, batch_id)
            .await?
            .ok_or(ImportError::NotFound)?;
        if !batch.is_pending() {
            return Err(ImportError::InvalidState);
        }
        let now = self.clock.now();
        batch.status = ImportStatus::Cancelled;
        batch.updated_at = now;
        self.repository.update_batch(&batch).await?;
        self.repository
            .clear_payloads_and_cells(owner_id, batch_id)
            .await?;
        self.record(
            owner_id,
            "import.cancelled",
            batch.id,
            batch.total_rows,
            "success",
        );
        Ok(())
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "row finalisation needs the full batch context"
    )]
    async fn finalize_rows(
        &self,
        owner_id: Uuid,
        batch_id: Uuid,
        source_kind: ImportSourceKind,
        dataset: DatasetKind,
        extracted: Vec<ExtractedRow>,
        snapshot: &CatalogSnapshot,
        now: DateTime<Utc>,
    ) -> Result<Vec<ImportRow>, ImportError> {
        let mut prepared: Vec<(ExtractedRow, Option<RowIssue>)> =
            Vec::with_capacity(extracted.len());
        for mut row in extracted {
            let issue = resolve_catalogs(&mut row, snapshot, dataset);
            prepared.push((row, issue));
        }
        pair_conversions(&mut prepared);

        let mut occurrences: HashMap<String, u32> = HashMap::new();
        let mut pending = Vec::with_capacity(prepared.len());
        for (row, issue) in prepared {
            let base = match &row.payload {
                ImportRowPayload::Transaction(fields) => {
                    transaction_base(source_kind.as_str(), fields)
                }
                ImportRowPayload::Investment(fields) => {
                    investment_base(source_kind.as_str(), fields)
                }
            };
            let counter = occurrences.entry(base.clone()).or_insert(0);
            *counter += 1;
            let external_id = stable_external_id(&base, *counter);
            pending.push((row, issue, external_id));
        }

        let ids: Vec<String> = pending
            .iter()
            .map(|(_, _, external_id)| external_id.clone())
            .collect();
        let existing = self
            .duplicates
            .existing_external_ids(owner_id, dataset, &ids)
            .await?;
        let mut seen_ids: HashSet<String> = HashSet::new();

        let mut rows = Vec::with_capacity(pending.len());
        for (extracted, issue, external_id) in pending {
            let mut payload = extracted.payload;
            let mut error = issue;
            let status = if error.is_some() {
                ImportRowStatus::Invalid
            } else {
                classify_external_id(&external_id, &existing, &mut seen_ids)
            };
            let warnings = extracted.warnings;
            attach_warnings(&mut payload, &warnings);
            let include = status == ImportRowStatus::New;
            let category_id = match &payload {
                ImportRowPayload::Transaction(fields) => fields.category_id,
                ImportRowPayload::Investment(_) => None,
            };
            if let ImportRowPayload::Transaction(fields) = &mut payload {
                fields.category_id = category_id;
            }
            let (error_code, error_detail) = match error.take() {
                Some(issue) => (Some(issue.code.to_string()), Some(issue.detail)),
                None => (None, None),
            };
            let row = ImportRow {
                id: Uuid::new_v4(),
                owner_id,
                batch_id,
                row_number: extracted.row_number,
                external_id,
                payload,
                status,
                include,
                category_id,
                error_code,
                error_detail,
                target_transaction_id: None,
                target_investment_op_id: None,
                created_at: now,
                updated_at: now,
            };
            row.validate()?;
            rows.push(row);
        }
        rows.sort_by_key(|row| row.row_number);
        Ok(rows)
    }

    async fn recompute_duplicate_status(
        &self,
        owner_id: Uuid,
        dataset: DatasetKind,
        rows: &mut [ImportRow],
        touched: &[Uuid],
    ) -> Result<(), ImportError> {
        let candidates: Vec<String> = rows
            .iter()
            .filter(|row| touched.contains(&row.id) && row.error_code.is_none())
            .map(|row| row.external_id.clone())
            .collect();
        if candidates.is_empty() {
            return Ok(());
        }
        let existing = self
            .duplicates
            .existing_external_ids(owner_id, dataset, &candidates)
            .await?;
        for row in rows
            .iter_mut()
            .filter(|row| touched.contains(&row.id) && row.error_code.is_none())
        {
            if existing.contains(&row.external_id) {
                row.status = ImportRowStatus::Duplicate;
                row.include = false;
            } else if row.status == ImportRowStatus::Invalid {
                row.status = ImportRowStatus::New;
                row.include = true;
            }
        }
        Ok(())
    }

    fn record(
        &self,
        actor_id: Uuid,
        action: &'static str,
        batch_id: Uuid,
        total_rows: u32,
        result: &'static str,
    ) {
        self.audit.record(AuditEvent {
            actor_id,
            action,
            batch_id,
            total_rows,
            result,
        });
    }
}

fn apply_write_outcome(
    row: &mut ImportRow,
    outcome: Result<Uuid, ImportWriteError>,
    set_target: impl FnOnce(&mut ImportRow, Uuid),
) {
    match outcome {
        Ok(id) => {
            row.status = ImportRowStatus::Imported;
            row.clear_issue();
            set_target(row, id);
        }
        Err(ImportWriteError::Duplicate) => {
            row.status = ImportRowStatus::Skipped;
            row.set_issue(
                DUPLICATE_EXTERNAL_ID,
                "already imported by a previous batch",
            );
        }
        Err(ImportWriteError::InvalidReference(detail)) => {
            row.status = ImportRowStatus::Rejected;
            row.set_issue("invalid_reference", detail);
        }
        Err(ImportWriteError::Validation(detail)) => {
            row.status = ImportRowStatus::Rejected;
            row.set_issue("validation_error", detail);
        }
        Err(ImportWriteError::Internal(detail)) => {
            row.status = ImportRowStatus::Rejected;
            row.set_issue("internal_error", detail);
        }
    }
}

fn resolve_catalogs(
    row: &mut ExtractedRow,
    snapshot: &CatalogSnapshot,
    dataset: DatasetKind,
) -> Option<RowIssue> {
    let mut issue = row.issue.take();
    match (&mut row.payload, dataset) {
        (ImportRowPayload::Transaction(fields), DatasetKind::Transactions) => {
            if let Some(name) = fields.category_name.as_deref().map(str::trim) {
                if !name.is_empty() {
                    if let Some(id) = snapshot.category_id(name) {
                        fields.category_id = Some(id);
                    } else if issue.is_none() {
                        issue = Some(RowIssue::new(
                            "unknown_category",
                            format!("unknown category: {name}"),
                        ));
                    }
                }
            }
            fields.custodian_id = resolve_transaction_custodian(
                fields.custodian_name.as_deref(),
                snapshot,
                &mut issue,
            );
            fields.custodian_to_id = resolve_transaction_custodian(
                fields.custodian_to_name.as_deref(),
                snapshot,
                &mut issue,
            );
            if matches!(fields.kind, Some(TransactionKind::Transfer)) {
                if fields.custodian_id.is_none() || fields.custodian_to_id.is_none() {
                    if issue.is_none() {
                        issue = Some(RowIssue::new(
                            "invalid_transfer",
                            "transfer origin and destination must exist in the custodians catalog",
                        ));
                    }
                } else if fields.custodian_id == fields.custodian_to_id && issue.is_none() {
                    issue = Some(RowIssue::new(
                        "invalid_transfer",
                        "transfer origin and destination must differ",
                    ));
                }
            }
        }
        (ImportRowPayload::Investment(fields), DatasetKind::Investments) => {
            if let Some(symbol) = fields.asset_symbol.as_deref().map(str::trim) {
                if symbol.is_empty() {
                    if issue.is_none() {
                        issue = Some(RowIssue::new("unknown_asset", "missing asset symbol"));
                    }
                } else if let Some(id) = snapshot.asset_id(symbol) {
                    fields.asset_id = Some(id);
                } else if issue.is_none() {
                    issue = Some(RowIssue::new(
                        "unknown_asset",
                        format!("unknown asset: {symbol}"),
                    ));
                }
            }
            let is_transfer = matches!(fields.kind, Some(InvestmentKind::Transfer));
            if is_transfer {
                let origin = snapshot.custodian_id(fields.custodian_name.as_deref().unwrap_or(""));
                let destination =
                    snapshot.custodian_id(fields.custodian_to_name.as_deref().unwrap_or(""));
                fields.custodian_id = origin;
                fields.custodian_to_id = destination;
                if origin.is_none() || destination.is_none() {
                    if issue.is_none() {
                        issue = Some(RowIssue::new(
                            "invalid_transfer",
                            "transfer origin and destination must exist in the custodians catalog",
                        ));
                    }
                } else if origin == destination && issue.is_none() {
                    issue = Some(RowIssue::new(
                        "invalid_transfer",
                        "transfer origin and destination must differ",
                    ));
                }
            } else if let Some(name) = fields.custodian_name.as_deref().map(str::trim) {
                if !name.is_empty() {
                    match snapshot.custodian_id(name) {
                        Some(id) => fields.custodian_id = Some(id),
                        None => fields.warnings.push("unknown_custodian".to_string()),
                    }
                }
            }
        }
        (_, _) => {
            if issue.is_none() {
                issue = Some(RowIssue::new("invalid_row", "payload/dataset mismatch"));
            }
        }
    }
    issue
}

fn resolve_transaction_custodian(
    name: Option<&str>,
    snapshot: &CatalogSnapshot,
    issue: &mut Option<RowIssue>,
) -> Option<Uuid> {
    let name = name.map(str::trim).filter(|name| !name.is_empty())?;
    match snapshot.custodian_id(name) {
        Some(id) => Some(id),
        None => {
            if issue.is_none() {
                *issue = Some(RowIssue::new(
                    "unknown_custodian",
                    format!("unknown custodian: {name}"),
                ));
            }
            None
        }
    }
}

fn pair_conversions(prepared: &mut [(ExtractedRow, Option<RowIssue>)]) {
    use chrono::NaiveDate;

    let mut by_date: HashMap<NaiveDate, Vec<usize>> = HashMap::new();
    for (index, (row, _)) in prepared.iter().enumerate() {
        if let ImportRowPayload::Investment(fields) = &row.payload
            && fields.kind.is_some_and(InvestmentKind::is_conversion)
            && let Some(date) = fields.date
        {
            by_date.entry(date).or_default().push(index);
        }
    }
    let mut paired = HashSet::new();
    for indexes in by_date.values() {
        if indexes.len() == 2 {
            let conversion_id = Uuid::new_v4();
            for index in indexes {
                if let ImportRowPayload::Investment(fields) = &mut prepared[*index].0.payload {
                    fields.conversion_id = Some(conversion_id);
                }
                paired.insert(*index);
            }
            continue;
        }
        let mut by_note: HashMap<String, Vec<usize>> = HashMap::new();
        for index in indexes {
            if let ImportRowPayload::Investment(fields) = &prepared[*index].0.payload
                && let Some(note) = fields.note.as_deref()
            {
                let key = normalize_whitespace(note).to_ascii_lowercase();
                if !key.is_empty() {
                    by_note.entry(key).or_default().push(*index);
                }
            }
        }
        for note_indexes in by_note.values() {
            if note_indexes.len() == 2 {
                let conversion_id = Uuid::new_v4();
                for index in note_indexes {
                    if let ImportRowPayload::Investment(fields) = &mut prepared[*index].0.payload {
                        fields.conversion_id = Some(conversion_id);
                    }
                    paired.insert(*index);
                }
            }
        }
    }
    for (index, (row, _)) in prepared.iter_mut().enumerate() {
        if let ImportRowPayload::Investment(fields) = &mut row.payload
            && fields.kind.is_some_and(InvestmentKind::is_conversion)
            && !paired.contains(&index)
        {
            fields.warnings.push("unpaired_conversion".to_string());
        }
    }
}

fn attach_warnings(payload: &mut ImportRowPayload, warnings: &[RowIssue]) {
    let target = match payload {
        ImportRowPayload::Transaction(fields) => &mut fields.warnings,
        ImportRowPayload::Investment(fields) => &mut fields.warnings,
    };
    for warning in warnings {
        if !target.iter().any(|existing| existing == warning.code) {
            target.push(warning.code.to_string());
        }
    }
}

fn imported_transaction(
    fields: &TransactionPayload,
    external_id: &str,
) -> Result<ImportedTransaction, ImportError> {
    let date = fields
        .date
        .ok_or(ImportError::InvalidRow("transaction has no date".into()))?;
    let kind = fields
        .kind
        .ok_or(ImportError::InvalidRow("transaction has no type".into()))?;
    let amount = fields
        .amount
        .as_ref()
        .ok_or(ImportError::InvalidRow("transaction has no amount".into()))?;
    Ok(ImportedTransaction {
        date,
        kind: match kind {
            TransactionKind::Income => ImportedTransactionKind::Income,
            TransactionKind::Expense => ImportedTransactionKind::Expense,
            TransactionKind::Transfer => ImportedTransactionKind::Transfer,
        },
        money: amount.clone(),
        category_id: fields.category_id,
        note: fields.note.clone(),
        custodian_id: fields.custodian_id,
        custodian_to_id: fields.custodian_to_id,
        external_id: external_id.to_string(),
    })
}

fn imported_investment(
    fields: &InvestmentPayload,
    external_id: &str,
) -> Result<ImportedInvestmentOp, ImportError> {
    let date = fields
        .date
        .ok_or(ImportError::InvalidRow("investment has no date".into()))?;
    let asset_id = fields
        .asset_id
        .ok_or(ImportError::InvalidRow("investment has no asset".into()))?;
    let kind = fields.kind.ok_or(ImportError::InvalidRow(
        "investment has no operation type".into(),
    ))?;
    let quantity = fields
        .quantity
        .ok_or(ImportError::InvalidRow("investment has no quantity".into()))?;
    Ok(ImportedInvestmentOp {
        date,
        asset_id,
        kind: match kind {
            InvestmentKind::Buy => ImportedOpKind::Buy,
            InvestmentKind::Sell => ImportedOpKind::Sell,
            InvestmentKind::Transfer => ImportedOpKind::Transfer,
            InvestmentKind::Bonus => ImportedOpKind::Bonus,
            InvestmentKind::Yield => ImportedOpKind::Yield,
            InvestmentKind::Adjustment => ImportedOpKind::Adjustment,
            InvestmentKind::ConversionIn => ImportedOpKind::ConversionIn,
            InvestmentKind::ConversionOut => ImportedOpKind::ConversionOut,
        },
        quantity,
        fiat_amount: fields.fiat_amount.clone(),
        fiat_currency: Currency::Mxn,
        price_usd: fields.price_usd.clone(),
        fee_usd: fields.fee_usd.clone(),
        custodian_id: fields.custodian_id,
        custodian_to_id: fields.custodian_to_id,
        conversion_id: fields.conversion_id,
        note: fields.note.clone(),
        external_id: external_id.to_string(),
    })
}

fn row_matches(row: &ImportRow, needle: &str) -> bool {
    let note = row.payload.note().unwrap_or_default().to_lowercase();
    let category = match &row.payload {
        ImportRowPayload::Transaction(fields) => fields
            .category_name
            .as_deref()
            .unwrap_or_default()
            .to_lowercase(),
        ImportRowPayload::Investment(fields) => fields
            .asset_symbol
            .as_deref()
            .unwrap_or_default()
            .to_lowercase(),
    };
    row.external_id.to_lowercase().contains(needle)
        || note.contains(needle)
        || category.contains(needle)
        || row
            .error_code
            .as_deref()
            .unwrap_or_default()
            .to_lowercase()
            .contains(needle)
}

pub fn sanitize_filename(filename: &str) -> String {
    let base = filename
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(filename)
        .chars()
        .filter(|ch| !ch.is_control())
        .collect::<String>();
    let trimmed = base.trim();
    if trimmed.is_empty() {
        return "import.csv".to_string();
    }
    trimmed.chars().take(255).collect()
}

fn has_unsupported_extension(filename: &str) -> bool {
    let lower = filename.to_ascii_lowercase();
    [".xlsx", ".xls", ".xlsm", ".zip"]
        .iter()
        .any(|ext| lower.ends_with(ext))
}

fn looks_like_excel_or_zip(bytes: &[u8]) -> bool {
    bytes.starts_with(b"PK\x03\x04")
        || bytes.starts_with(b"PK\x05\x06")
        || bytes.starts_with(b"PK\x07\x08")
        || bytes.starts_with(&[0xD0, 0xCF, 0x11, 0xE0])
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

fn clamp_limit(value: Option<u32>, default: u32, max: u32) -> u32 {
    match value {
        Some(0) | None => default,
        Some(value) => value.min(max),
    }
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

pub struct TracingAuditSink;

impl AuditSink for TracingAuditSink {
    fn record(&self, event: AuditEvent) {
        tracing::info!(
            target: "audit",
            actor_id = %event.actor_id,
            action = event.action,
            batch_id = %event.batch_id,
            total_rows = event.total_rows,
            result = event.result,
            trace_id = request_id::current().as_deref().unwrap_or("-"),
            "import mutation"
        );
    }
}
