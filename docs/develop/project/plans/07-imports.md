# 07. Imports — Plan

Status: **done** (2026-12-04)
Roadmap ref: `m1.7` — `docs/develop/project/roadmap.md`
Sources of truth: `docs/use-cases-and-research.md` (UC-04/05, §1 sheet semantics,
§2.6 acceptance, Topic 9 formulas, Topic 10 migration), `docs/develop/project/plans/`
`01-auth.md`…`04-investments.md`, `docs/develop/database/erd.md`,
`docs/development-standard.md` (§§1–8), `docs/auth.md`,
`docs/develop/UX-UI/UI/navigation-map.md` §4.2, the design-system routes
`imports/{index,[id]}.md`, and the import source workbook
`docs/examples/Gastos.xlsx`.

## Goal

Let an authenticated owner replace the Google Sheets workbook by importing their
history: upload a CSV (including a Google Sheets **export**), preview parsed rows
server-side, detect duplicates and invalid rows, categorize in bulk, and confirm.
Confirm writes real `transactions` / `investment_ops` through the owning features'
public application boundaries. Re-importing the same history must be idempotent
(difference $0.00 against the workbook's Dash-Ahorro totals for the acceptance
fixture). This completes Phase 1.

## Scope

- Use cases: **UC-04** (import existing Data + Investing history with preview and
  duplicate detection) and **UC-05** (upload a source CSV when no API exists).
- In scope:
  - CSV upload for two datasets: **transactions** (workbook `Data` tab) and
    **investments** (workbook `Investing` tab).
  - **No exact file format is required (locked).** The uploader detects the
    header row, then maps the file's header names to canonical fields using a
    deterministic alias matcher first and an **AI-assisted header mapper** when
    headers are unknown/ambiguous. The AI is sent **only header names** (never
    row values); values are extracted programmatically after the mapping is
    accepted, and the user can review/correct the mapping in the preview.
  - “Google Sheets import” in the MVP means uploading a **Sheet exported as CSV**.
    One CSV = one sheet/dataset; a multi-tab workbook is exported tab by tab.
  - Server-side persisted preview batch (`/imports/[id]` reviews a batch, not an
    in-memory upload), duplicate detection, invalid-row reporting, bulk category
    assignment, include/exclude, confirm, cancel, and import history.
  - Idempotent writes with `source = 'import'` and a stable `external_id`, using the
    `UNIQUE(owner_id, source, external_id)` keys delivered by m1.3/m1.4.
  - Transfer mapping to the locked m1.3/m1.4 one-row from/to shape.
- Out of scope / deferred:
  - **Live Google Sheets API/OAuth**: no Sheets API call, no OAuth, no Sheets
    credentials. The optional AI header-mapper key is an env-only secret (see
    Security) and is not a Google credential.
  - Provider-specific hard-coded export schemas (Mercado Pago/Bitso) beyond what
    the generic mapping handles; provider samples still improve mapping quality,
    and real integrations are m2.1–m2.4.
  - Background/scheduled source CSV **sync** (`m2.x`); this module is a one-shot
    upload.
  - OCR screenshot capture (`m3.1`), exports/encrypted backup (`m2.10`),
    reconciliation adjustments (`m2.6`), recurring (`m2.8`).
  - Direct `.xlsx` parsing (rejected with guidance to export CSV) and multi-file
    uploads. These are deliberate MVP simplifications.
  - Historical market-price backfill (see “Price limitation”).

## Dependencies

- **Requires:** `m1.1` auth (`AuthUser`, owner scoping, `AppError`), `m1.2`
  catalogs (global `categories`, `custodians`, `assets` for name→id resolution),
  `m1.3` transactions (`custodian_to_id` transfer model,
  `UNIQUE(owner_id, source, external_id)`, and the import-writer hook below), and
  `m1.4` investments (operation model, owner unique key, and its import-writer
  hook).
- **Consumes the m1.5 price limitation:** free tier has **no historical price
  backfill**. Imported investment/transaction data carries the workbook's recorded
  `fiat_amount` / `price_usd` facts; past-date valuation uses those facts or
  manual `price_snapshots` entered in m1.5. This plan never fetches or synthesizes
  historical market prices, FX rates, or snapshots.
- **Enables:** nothing new inside Phase 1 — it completes the MVP. It is the data
  path that lets `m1.6` prove the UC-04 acceptance criterion
  (“imported monthly totals match Dash-Ahorro, difference $0.00”). m2.6
  reconciliation and m2.10 exports may reuse the audit/history shape later.

## Design

### Domain (`apps/backend/src/features/imports/domain/`)

Files: `batch.rs`, `row.rs`, `mapping.rs`, `parsing.rs`, `error.rs`, `mod.rs`.

```text
ImportBatch {
    id, owner_id,
    filename: String,              // sanitized display name, never a path
    source_kind: ImportSourceKind, // sheets_export | source_csv
    dataset_kind: DatasetKind,     // transactions | investments
    file_hash: String,             // lowercase hex sha-256 of the raw bytes
    status: ImportStatus,          // pending_review | confirmed | cancelled | failed
    total_rows, imported_rows, duplicate_rows, rejected_rows: u32,
    header_row: u32,               // 1-based row index detected as the header
    mapping: HeaderMapping,        // canonical field -> source column (see mapping.rs)
    mapping_source: MappingSource, // deterministic | ai | manual | hybrid
    created_at, updated_at: DateTime<Utc>,
    confirmed_at: Option<DateTime<Utc>>,
}

ImportRow {
    id, owner_id, batch_id,
    row_number: u32,               // 1-based source data row
    kind: RowKind,                 // transaction | investment
    external_id: String,           // stable, <= 255
    payload: ImportRowPayload,     // typed, no serde in domain
    status: ImportRowStatus,       // new | duplicate | invalid | imported | rejected | skipped
    include: bool,                 // default true for new; false for duplicates/invalid
    category_id: Option<Uuid>,     // transactions only; editable in preview
    error_code: Option<String>,    // stable parse/validation code
    error_detail: Option<String>,  // user-safe, <= 500
    target_transaction_id: Option<Uuid>,
    target_investment_op_id: Option<Uuid>,
}
```

Enums mirror DB `CHECK`s: `ImportSourceKind = SheetsExport | SourceCsv`
(`sheets_export | source_csv`), `DatasetKind = Transactions | Investments`
(`transactions | investments`), `ImportStatus = PendingReview | Confirmed |
Cancelled | Failed`, `ImportRowStatus = New | Duplicate | Invalid | Imported |
Rejected | Skipped`, `RowKind = Transaction | Investment`.

`ImportRowPayload` is a typed enum: `Transaction(ImportedTransactionFields)` or
`Investment(ImportedInvestmentFields)`. It contains exactly the normalised fields
mapped in “Column mapping” (no raw CSV line is kept). Money is
`shared::money::Money`; quantities are `rust_decimal::Decimal`.

**Invariants (domain, validated before persistence):**

1. Row/batch counts are non-negative; aggregate counts are always recomputed from
   rows during confirm, never trusted from the client.
2. A row belongs to exactly one batch and one owner; `row.owner_id` must equal
   `batch.owner_id` (enforced by the application and by owner-scoped queries).
3. `external_id` is non-empty, ASCII, ≤ 255 chars, and unique within a batch.
4. `include` may be true only for `new`/`duplicate` rows; `invalid`, `imported`,
   `rejected`, and `skipped` rows cannot be included.
5. `category_id` is valid only on transaction rows; investment rows reject it.
6. Editing a row (category/include) is allowed only while the batch is
   `pending_review`. Confirm is allowed only on `pending_review`.
7. Confirm is idempotent: a `confirmed` batch returns its stored summary without
   calling any writer. Cancelled/failed batches return `invalid_state`.
8. Parsed amounts never use floats; MXN money is at most 2 dp, quantities/prices
   keep up to 8 dp, and all conversions go through `Decimal` parsing.
9. Imported target rows always get `source = 'import'`, `status = 'confirmed'`, and
   the import `external_id`; the client cannot override these.

`ImportError` (`thiserror`, no transport deps): `NotFound`, `UnsupportedFile`,
`FileTooLarge`, `TooManyRows`, `Parse { code, detail }`, `DuplicateBatch`,
`InvalidState`, `InvalidRow`, `Validation`, `InvalidReference`, `Internal`.

`mapping.rs` (framework-agnostic; no HTTP/LLM types):

```text
HeaderMapping { fields: BTreeMap<CanonicalField, SourceColumn> }
SourceColumn  { header: String, index: u16, confidence: Option<Decimal> }
MappingSource = Deterministic | Ai | Manual | Hybrid
MappingProposal { header_row: u32, mapping: HeaderMapping,
                  source: MappingSource, warnings: Vec<MappingWarning> }
CanonicalField (transactions): Date | IncomeAmount | ExpenseAmount | Note |
    Category | Custodian | TransferFrom | TransferTo | TransactionType
CanonicalField (investments): Date | Asset | OpType | FiatAmount | Quantity |
    PriceUsd | Custodian | TransferFrom | FeeUsd | Note
```

Mapping invariants: required fields present per dataset (transaction: date +
income/expense amount; investment: date + asset + op type + quantity); column
indexes in range and unique where a field is exclusive; header strings match the
parsed header row; a proposal is accepted only if it can be validated — the AI
never writes prose into the mapping.

### Header mapping: deterministic + AI-assisted (LOCKED)

This replaces a rigid header template. Pipeline for every upload:

1. Parse the bounded CSV into a **cell grid** (headers + data rows) and detect the
   header row (first non-empty row within the first 10; a deterministic heuristic,
   optionally confirmed by the AI) — the workbook uses row 2 for `Data` and row 1
   for `Investing`.
2. **Deterministic matcher** normalises headers (case/accent/space-insensitive) and
   maps against the alias catalog in “Column mapping”. This always runs.
3. If required fields are missing or ambiguous **and** the AI mapper is enabled,
   call the `HeaderMapper` port with **only**: the dataset kind, the header names,
   and the canonical-field catalog with descriptions. **No row values, amounts,
   notes, dates, or file bytes are ever sent to the AI.**
4. Validate the AI response against a strict JSON schema (field → header name,
   confidence). Invalid/unknown output or a timeout → fall back to the
   deterministic mapping with a warning; the upload never fails because the AI is
   unavailable.
5. Persist the proposal (`header_row`, `mapping`, `mapping_source`,
   per-field confidence) with the batch, then **extract values programmatically**
   from the staged cell grid. The user reviews/corrects the mapping in
   `/imports/[id]`; `PATCH /imports/{id}/mapping` re-runs extraction and validation
   from the stored cell grid (no re-upload).

Staging: raw upload bytes are **not** stored; a bounded, owner-scoped cell grid
(same 5 MiB/20k rows/64 cols caps) is stored server-side until the batch is
confirmed/cancelled, so mapping corrections are possible. It is cleared on
confirm/cancel (retention still an open question). The mapping cache keyed by
`sha256(dataset_kind + header names)` may be reused to avoid repeat AI calls.

**Provider/config (env-only):** `IMPORT_MAPPER_PROVIDER` (`deterministic` |
`openai_compatible`, default deterministic-with-AI-when-key-present),
`IMPORT_MAPPER_BASE_URL` (defaults to OpenRouter,
`https://openrouter.ai/api/v1`), `IMPORT_MAPPER_API_KEY`, `IMPORT_MAPPER_MODEL`
(required when the AI mapper is enabled; there is no hardcoded default),
`IMPORT_MAPPER_TIMEOUT_SECS`, and the optional OpenRouter attribution headers
`IMPORT_MAPPER_HTTP_REFERER` / `IMPORT_MAPPER_APP_TITLE` (sent only when set). If
no key is set, the feature works fully with the deterministic matcher + manual
mapping corrections. If a key is set but the model is missing, a warning is
logged and the AI mapper stays disabled. Keys are never logged, serialized, or
returned.

### CSV parsing rules (`domain/parsing.rs` + `adapters/parsing/csv.rs`)

Parsing is a pure domain/adapters function tested without I/O. The upload is read
into a bounded buffer, parsed with the `csv` crate (RFC 4180, quotes, CRLF/LF),
then normalised into rows.

- **Encoding:** UTF-8 (strip a leading BOM). Invalid UTF-8 → `parse_error`.
  Delimiter auto-detected from the header among `,`, `;`, tab (Spanish exports use
  `;`); one delimiter per file.
- **Size/limits:** max **5 MiB** upload, max **20,000 data rows**, max 64 columns,
  max 20,000 × payload memory. Limits are constants in the feature (no new env);
  enforced before and during parsing to avoid unbounded memory.
- **Header mapping:** deterministic aliases first, then the optional AI mapper
  (see “Header mapping: deterministic + AI-assisted”). Extra/unknown columns are
  ignored (never writable) and the `Data` summary columns are explicitly ignored.
  If required fields remain unmapped after the proposal (and the user has not
  corrected the mapping), rows are marked `invalid` with
  `parse_error: missing_mapping`; the upload itself still succeeds and is
  fixable in the preview (no `unknown_headers` hard failure).
- **Blank rows:** fully empty rows are skipped. A row with a note but no date or no
  amount is `invalid`.
- **Dates:** accept ISO `YYYY-MM-DD`; workbook `m/d/yyyy` (header says
  `Dia (mm/dd/yyyy)`; research Topic 10 also says `m/d/yyyy`); Spanish
  `dd/MM/yyyy`; and `d/m/yyyy` for `source_csv`. Also accept an **Excel serial
  number** (the `.xlsx` stores serials; e.g. `45509` → `2024-08-05`) in the range
  `1..=2,958,465` using the 1900 date system. Ambiguous `d/m` vs `m/d` is resolved
  by the template: `sheets_export` uses month-first, `source_csv` uses day-first;
  a genuinely ambiguous value is imported with a non-blocking
  `ambiguous_date` warning. Impossible dates → `invalid_date`.
- **Money/decimals:** strip `$`, `MXN`, `USD`, quotes, non-breaking spaces and
  ordinary spaces; support parentheses negatives; never float. Separator rule:
  - both `.` and `,` present → the **rightmost** is the decimal separator, the
    other is grouping (`1,234.56` and `1.234,56` both → `1234.56`);
  - only one separator, **money** field, 1–2 trailing digits → decimal;
    3 trailing digits → thousands (`1,234` → `1234.00`, `1.234` → `1234.00`);
  - only one separator, **quantity/price** field → treat as decimal when it has
    ≤ 8 trailing digits and there is no repeated grouping; otherwise reject
    `ambiguous_number`;
  - reject > 2 dp for MXN transaction amounts (`amount_scale`); quantities/prices
    are kept exactly up to 8 dp. Negative Data amounts are invalid; investment
    `Venta` quantity signs are normalised, except `adjustment` which keeps its
    sign (see mapping).
- **Text:** trim notes; empty → `None`; note > 1000 chars → `invalid` (matches
  m1.3). Category and custodian names are trimmed and resolved case-insensitively
  against the global catalogs.
- **Formula safety:** a cell is always data. Values beginning with `=`, `+`, `@`
  (or `-` outside numeric fields) are treated as literal text; nothing is
  evaluated. `.xlsx`/ZIP magic is rejected as `unsupported_file` (no workbook
  parsing).
- **Error codes (row-level):** `invalid_date`, `ambiguous_date` (warning),
  `ambiguous_number`, `invalid_number`, `amount_scale`, `negative_amount`,
  `ambiguous_amount`, `unknown_category`, `unknown_custodian`, `unknown_asset`,
  `invalid_transfer`, `missing_transfer_origin`, `missing_adjustment_reason`,
  `unsupported_type`, `unpaired_conversion` (warning), `row_too_long`,
  `invalid_row`.

### Stable `external_id` and duplicate strategy

For every parsed row, compute a stable external id **before** any preview edits:

```text
base = join("|", source_kind, dataset_kind, date, normalized_type,
            signed/absolute amount or quantity, normalized_note,
            asset_symbol?, custodian?, # investment fields)
occurrence = 1-based index among earlier rows in this batch with the same base
external_id = "import:v1:" + hex(sha256(base + "|" + occurrence))
```

- **Excluded from the hash:** row number, category, any user edit made during
  preview, filename, batch id and timestamps. This makes the id stable across
  re-exports and across a user categorizing rows in the preview.
- **Included:** the immutable source semantics (date, type, amount/quantity,
  normalised note, asset/custodian for investments). `occurrence` preserves
  genuinely identical rows (two `$24.00 Pasajes` on the same day) while reordering
  identical rows still produces the same multiset of ids.
- **Preview duplicate detection:** a row is `duplicate` when its `external_id`
  already exists in the target table with `(owner_id, source='import',
  external_id)` (`transactions` or `investment_ops`), **or** an earlier row in the
  same batch has the same `external_id` (DB-level `UNIQUE(batch_id, external_id)`).
  Duplicate rows default to `include = false`; the UI may force them in.
- **Confirm duplicate handling:** the target unique key is the final authority.
  An insert that hits `DuplicateExternalId` is recorded as `skipped` and never
  fails the batch. Thus re-import is idempotent: the second confirm writes zero
  rows and returns the same counts.
- **Duplicate batch:** uploading bytes whose `(owner_id, file_hash)` matches an
  existing **`pending_review`** batch returns `409 duplicate_batch` with the
  existing batch id. A previously `confirmed` or `cancelled` batch does not block
  a re-upload; its rows show up as duplicates (`confirmed`) or start fresh
  (`cancelled`).
- **Import source value:** both target writers force `source = 'import'`; import
  rows never use `manual`, so manual entries with `external_id = NULL` never
  collide.
- The source of truth for duplicates is the **target tables**, not `import_rows`;
  a cancelled/failed batch never blocks a genuine future import.

### Price limitation (m1.5 interlock — recorded, not promised)

The workbook's `Monto Fiat` (MXN) and `Precio Activo (USD)` are facts of each
operation. Imports preserve them verbatim (after sign normalisation); they are not
market data and are never overwritten by valuation. Historical market prices are
**not** backfilled by this module (m1.5 free tier has no historical backfill).
m1.4 valuation therefore uses (a) the recorded operation price and/or (b) manual
`price_snapshots` from m1.5. A past-dated asset with neither is reported as
`unpriced` by m1.4, never silently valued at 0. Imported transactions are MXN; no
FX conversion is performed. The import UI copy must not promise historical prices.

### Application (`apps/backend/src/features/imports/application/`)

Files: `ports.rs`, `service.rs`, `mod.rs`.

Use cases (`ImportService`):

- `upload_and_parse(actor, UploadInput) -> ImportBatchView` — enforce
  `pending_review` file-hash uniqueness, parse the cell grid, detect the header
  row, propose the mapping (deterministic → optional AI), extract values
  programmatically, resolve catalogs, compute ids, pre-mark
  duplicates/invalid rows, persist batch + mapping + staged cells + rows in one
  DB transaction, audit `import.uploaded`.
- `update_mapping(actor, id, HeaderMapping) -> ImportBatchView` — `pending_review`
  only; persist the user-corrected mapping (`mapping_source = manual`/`hybrid`)
  and re-extract every row from the staged cell grid, recompute
  validation/duplicate status, audit `import.mapping_updated`.
- `list_history(actor, filter, page) -> ImportBatchPage` — owner-scoped, order
  `created_at DESC, id DESC`, keyset cursor.
- `get_batch(actor, id, RowQuery) -> ImportBatchDetail` — batch summary + a page
  of rows (`row_status`, `q`, `row_cursor`, `row_limit`), owner-scoped.
- `bulk_update_rows(actor, id, RowPatch) -> ImportBatchView` — apply one
  operation (category or include) to 1–1000 selected rows in a
  `pending_review` batch. Category changes do not alter `external_id`. Unknown
  category → `invalid_reference`. Recompute row status when an
  `unknown_category` row becomes fixable.
- `confirm_import(actor, id) -> ConfirmResult` — idempotent; process eligible rows
  (`include = true` and status `new`/forced `duplicate`) through the write ports,
  update each row to `imported`/`skipped`/`rejected`, recompute batch counts, mark
  `confirmed`, audit `import.confirmed`. A previously confirmed batch returns the
  stored summary unchanged.
- `cancel_import(actor, id) -> ()` — only `pending_review`; status `cancelled`,
  clear payloads + `import_cells` staging, audit `import.cancelled`; 204.

Ports (outbound, imports-owned):

- `ImportBatchRepository` — create batch+rows atomically, find/list owner-scoped,
  update batch/rows, recompute counts.
- `DuplicateChecker` — batch lookup of existing `external_id`s in
  `transactions`/`investment_ops` for `source='import'`. This is a **read-only
  projection** across target tables for idempotency; it never writes and never
  calls another feature's adapters. The write side still goes through ports.
- `CsvParser` — parse bytes into a bounded `CellGrid` (header row + cells).
- `HeaderMapper` — `propose(dataset_kind, headers) -> MappingProposal`; the AI
  adapter is optional and always has a deterministic fallback (see below).
- `RowExtractor` — deterministic mapping of `CellGrid` + `HeaderMapping` →
  normalised rows (never an AI call).
- `ImportCellStore` — persist/load/clear the staged cell grid (owner-scoped).
- Shared write ports (below).
- `Clock` — injectable for deterministic audit/timestamps in tests.

### Cross-feature writes: explicit shared write ports (chosen approach)

Imports **must not** reach into `transactions`/`investments` adapters. The chosen
approach is **explicit outbound write ports in the shared kernel, implemented by
the owning features and wired in `main.rs`** (the same pattern as m1.4's
`PriceReader`):

- New `shared/application/ports/import_writer.rs` defines:
  - value types `ImportedTransaction`, `ImportedInvestmentOp`,
    `ImportedTransactionKind`, `ImportedOpKind`, `WrittenRecord`;
  - `ImportWriteError { Duplicate, InvalidReference(String), Validation(String),
    Internal }`;
  - traits `TransactionWriter { async fn create_imported(&self, owner_id,
    ImportedTransaction) -> Result<WrittenRecord, ImportWriteError> }` and
    `InvestmentOpWriter { … }`.
- `features/transactions/adapters/import_writer.rs` implements
  `TransactionWriter` by calling a new public
  `TransactionService::create_from_import(owner_id, input)` that forces
  `source=Import`, `status=Confirmed`, validates the m1.3 transfer invariants and
  persists. `features/investments/adapters/import_writer.rs` does the same for
  `create_operation_from_import` (m1.4 invariants, including timeline/sell checks).
- `main.rs` constructs the target services, wraps each in its writer adapter, and
  injects `Arc<dyn TransactionWriter>` + `Arc<dyn InvestmentOpWriter>` into
  `ImportService`. `features/imports` depends only on the shared traits, never on
  another feature's application/adapters.
- **Confirm is per-row and resumable, not one cross-feature DB transaction.**
  Each eligible row is written through the port; success/duplicate/validation is
  recorded on the import row. A crash leaves already-written rows in the targets
  (protected by the unique key) and the batch `pending_review`; re-confirm resumes
  and skips them. This is safe and honest; a single all-or-nothing transaction
  across features is explicitly rejected.
- **Required target hooks** (coordinate with m1.3/m1.4 before execution): the
  public `create_from_import` / `create_operation_from_import` methods and the two
  writer adapters. They are the only target-feature changes; m1.7 does not edit
  target domain internals.

### Adapters (`apps/backend/src/features/imports/adapters/`)

- `http/`: `dto.rs`, `handlers.rs`, `mod.rs` (router, multipart extractor,
  `From<ImportError> for AppError`, `DefaultBodyLimit`). Thin handlers call the
  service. Multipart fields: `file` (required), `dataset_kind` (required:
  `transactions | investments`), optional `source_kind` (default `source_csv`).
  The dataset kind selects the canonical-field catalog used by the mapper; it is
  not inferred from arbitrary headers. `deny_unknown_fields` on JSON DTOs; multipart
  fields are explicitly whitelisted. Filename is sanitized for display only.
- `persistence/`: `batch_repository.rs`, `row_repository.rs` (or one repository),
  `duplicates.rs`. Compile-time checked `sqlx::query!`/`query_as!`; JSON payload
  mapped via a persistence DTO; every predicate includes `owner_id`; inserts set
  it from `AuthUser`. Unique violation on `(batch_id, external_id)` →
  duplicate row; batch/row not found → `NotFound`.
- `parsing/`: `csv.rs` implementing `CsvParser` with the `csv` crate and
  `rust_decimal` (no network, no DB); `mapping_deterministic.rs` (alias matcher);
  `mapping_llm.rs` (`HeaderMapper` over an OpenAI-compatible HTTP API — headers
  only, strict JSON response, timeout/retry, redacted key); `extract.rs`
  (`RowExtractor`). The LLM adapter is only constructed when the env key exists.

## Data model

### `apps/backend/migrations/0008_imports.sql` (this module owns exactly one)

The ERD has no import entities, so this module defines them minimally: one batch
per upload and one row per parsed line, persisted so `/imports/[id]` reviews a
real server-side batch. Server-side preview is chosen over a stateless preview
because it supports refresh-safe review, persisted bulk edits, resumable and
idempotent confirm, history, audit and strict owner scoping; the cost is bounded
storage (5 MiB/20k rows) and a retention policy (open question). Raw upload bytes
are **not** stored — only the SHA-256 hash, the header mapping, a bounded parsed
cell grid (`import_cells`, for mapping corrections) and normalised payloads. The
cell grid and payloads are cleared on confirm/cancel; the UI copy “raw file
deleted after confirm/discard” is true by construction.

```sql
-- Runs after 0003 catalogs, 0004 transactions, 0005 investments (and later 0006/0007).
-- Requires m1.3/m1.4 owner unique keys; no ERD change, import entities are additive.

create table import_batches (
    id             binary(16) primary key,
    owner_id       binary(16) not null,
    filename       varchar(255) not null,
    source_kind    varchar(32) not null,
    dataset_kind   varchar(20) not null,
    file_hash      char(64) not null,
    header_row     int not null default 1,
    header_mapping json not null,
    mapping_source varchar(20) not null default 'deterministic',
    status         varchar(20) not null default 'pending_review',
    total_rows     int not null default 0,
    imported_rows  int not null default 0,
    duplicate_rows int not null default 0,
    rejected_rows  int not null default 0,
    created_at     timestamp not null default current_timestamp,
    updated_at     timestamp not null default current_timestamp on update current_timestamp,
    confirmed_at   timestamp null,
    constraint import_batches_source_check
        check (source_kind in ('sheets_export', 'source_csv')),
    constraint import_batches_dataset_check
        check (dataset_kind in ('transactions', 'investments')),
    constraint import_batches_status_check
        check (status in ('pending_review', 'confirmed', 'cancelled', 'failed')),
    constraint import_batches_mapping_source_check
        check (mapping_source in ('deterministic', 'ai', 'manual', 'hybrid')),
    constraint import_batches_counts_check
        check (total_rows >= 0 and imported_rows >= 0
               and duplicate_rows >= 0 and rejected_rows >= 0),
    constraint import_batches_owner_fk
        foreign key (owner_id) references users (id) on delete cascade,
    index import_batches_owner_created_idx (owner_id, created_at, id),
    index import_batches_owner_status_idx (owner_id, status),
    index import_batches_owner_file_idx (owner_id, file_hash)
) engine = InnoDB default charset = utf8mb4 collate = utf8mb4_0900_ai_ci;

create table import_rows (
    id                        binary(16) primary key,
    owner_id                  binary(16) not null,
    batch_id                  binary(16) not null,
    row_number                int not null,
    kind                      varchar(20) not null,
    external_id               varchar(255) not null,
    payload                   json not null,
    validation_status         varchar(20) not null default 'new',
    include_row               tinyint(1) not null default 1,
    category_id               binary(16) null,
    error_code                varchar(64) null,
    error_detail              varchar(500) null,
    target_transaction_id     binary(16) null,
    target_investment_op_id   binary(16) null,
    created_at                timestamp not null default current_timestamp,
    updated_at                timestamp not null default current_timestamp on update current_timestamp,
    constraint import_rows_kind_check
        check (kind in ('transaction', 'investment')),
    constraint import_rows_status_check
        check (validation_status in
               ('new', 'duplicate', 'invalid', 'imported', 'rejected', 'skipped')),
    constraint import_rows_target_check
        check (not (target_transaction_id is not null
                    and target_investment_op_id is not null)),
    constraint import_rows_owner_fk
        foreign key (owner_id) references users (id) on delete cascade,
    constraint import_rows_batch_fk
        foreign key (batch_id) references import_batches (id) on delete cascade,
    constraint import_rows_category_fk
        foreign key (category_id) references categories (id) on delete set null,
    constraint import_rows_transaction_fk
        foreign key (target_transaction_id) references transactions (id) on delete set null,
    constraint import_rows_investment_fk
        foreign key (target_investment_op_id) references investment_ops (id) on delete set null,
    constraint import_rows_batch_row_uq unique (batch_id, row_number),
    constraint import_rows_batch_external_uq unique (batch_id, external_id),
    index import_rows_owner_batch_status_idx (owner_id, batch_id, validation_status),
    index import_rows_owner_external_idx (owner_id, external_id)
) engine = InnoDB default charset = utf8mb4 collate = utf8mb4_0900_ai_ci;

-- Bounded staging of the parsed cell grid so a mapping correction can re-extract
-- values without re-uploading. Cleared on confirm/cancel. Raw file bytes are
-- never stored.
create table import_cells (
    batch_id   binary(16) not null,
    row_number int not null,
    owner_id   binary(16) not null,
    cells      json not null,
    constraint import_cells_pk primary key (batch_id, row_number),
    constraint import_cells_batch_fk
        foreign key (batch_id) references import_batches (id) on delete cascade,
    constraint import_cells_owner_fk
        foreign key (owner_id) references users (id) on delete cascade,
    index import_cells_owner_idx (owner_id)
) engine = InnoDB default charset = utf8mb4 collate = utf8mb4_0900_ai_ci;
```

Notes: all ids are `BINARY(16)` generated in the app; money/quantities live in the
`payload` JSON and in the target tables (not duplicated as columns here);
timestamps are UTC `TIMESTAMP`, dates inside payload are user-local `DATE`
semantics. `file_hash` is not unique so re-upload after confirm/cancel is possible;
the application enforces “only one pending batch per `(owner, file_hash)`”.
`import_rows.owner_id` is denormalised for owner-scoped queries; the service
asserts it equals the batch owner. FKs to `transactions`/`investment_ops` require
those migrations to have run (m1.3/m1.4). `payload` and `import_cells` rows are
cleared on confirm/cancel (a longer retention policy is an open question).

## API

All routes under `/api/v1`, authenticated **owner** (`user` or `super_admin`, own
rows only), `snake_case`, RFC 3339 UTC timestamps, dates `YYYY-MM-DD`, money as
decimal strings. Multipart upload for `POST /imports`; JSON for the rest; every
JSON DTO uses `#[serde(deny_unknown_fields)]`.

| Method | Path | Role | Notes |
| --- | --- | --- | --- |
| POST | `/api/v1/imports` | auth (owner) | multipart `file` + required `dataset_kind` + optional `source_kind`; detects header row, proposes mapping (deterministic → optional AI), extracts values, persists a `pending_review` batch + staged cells; `201` + summary incl. mapping; `409 duplicate_batch` if a pending batch has the same hash |
| GET | `/api/v1/imports` | auth (owner) | history; `status`, `cursor`, `limit` (default 20, max 100); order `created_at DESC, id DESC`; `{items,next_cursor}` |
| GET | `/api/v1/imports/{id}` | auth (owner) | batch summary + mapping + detected `headers` + rows page; `row_status`, `q`, `row_cursor`, `row_limit` (default 200, max 1000); `{batch,rows,next_cursor,headers}`; foreign/missing → 404 |
| PATCH | `/api/v1/imports/{id}/mapping` | auth (owner) | set `{header_row?, mapping}`; re-extracts all rows from staged cells and re-validates; pending only; returns updated batch |
| PATCH | `/api/v1/imports/{id}/rows` | auth (owner) | bulk edit: `{row_ids, category_id}` **or** `{row_ids, include}`; 1–1000 ids; pending only; returns updated batch |
| POST | `/api/v1/imports/{id}/confirm` | auth (owner) | idempotent; writes eligible rows through the ports; returns final batch + rejected rows; confirmed → same summary |
| DELETE | `/api/v1/imports/{id}` | auth (owner) | cancel a pending batch; `204`; confirmed/cancelled → `409 invalid_state` |

Request/response DTO highlights:

- `ImportBatchResponse`: `id`, `filename`, `source_kind`, `dataset_kind`,
  `status`, `total_rows`, `imported_rows`, `duplicate_rows`, `rejected_rows`,
  `header_row`, `mapping` (canonical field → header + confidence),
  `mapping_source`, `mapping_warnings`, `created_at`, `confirmed_at`.
- `ImportRowResponse`: `id`, `row_number`, `kind`, `status`, `include`,
  `external_id`, `date`, `date_format_warning?`, `transaction_type?`,
  `amount?` (string), `currency?`, `note?`, `category_id?`, `category_name?`,
  `custodian_id?`, `custodian_to_name?`, `asset_symbol?`, `op_type?`,
  `quantity?` (string), `price_usd?` (string), `fee_usd?` (string),
  `error_code?`, `error_detail?`, `target_id?`. It never returns the raw CSV line.
- `PatchRowsRequest`: `{ "row_ids": ["uuid"], "category_id": "uuid" | null }` or
  `{ "row_ids": ["uuid"], "include": true|false }`. Exactly one operation;
  both/neither → `validation_error`. `category_id` on investment rows →
  `invalid_row`.
- `ConfirmImportResponse`: the final `ImportBatchResponse` plus `rejected` (first
  100 rows with `row_number` and `error_code`) and `skipped_duplicates` (count).

Stable problem codes (RFC 9457 via `AppError`): `import_not_found` (404),
`unsupported_file` (422), `parse_error` (422), `file_too_large` (413),
`too_many_rows` (422), `invalid_row` (422), `duplicate_batch` (409),
`invalid_state` (409), `invalid_reference` (422), `invalid_mapping` (422: bad
column index/header, missing required field, duplicate exclusive field),
`validation_error` (422), `invalid_body` (422), `forbidden` (403, defense in
depth), `missing_token` / `invalid_token` (401 from auth), `internal_error` (500).

**File limits:** max 5 MiB; max 20,000 data rows; `.csv` extension and
CSV-ish MIME (`text/csv`, `application/csv`, `text/plain`, `application/vnd.ms-
excel`); UTF-8; reject `.xlsx`/ZIP magic and binary content with
`unsupported_file`. The client reads limits from the error/response copy, not
hard-coded UI text only.

## Column mapping

This section is the **alias catalog** used by the deterministic matcher and as
prompt context for the AI mapper. No single file format is mandatory: unknown
headers are proposed by the AI (headers only) and are always editable in the
preview. The tables below document the known workbook aliases and their canonical
target fields; they are defaults, not a required format.

The workbook was inspected: `Data` header is row 2 and `Investing` header is row 1
(detected per upload, not hard-coded). `Data` has 673 date-bearing rows; summary
columns **H–N** are weekly summaries and MUST be ignored. `Investing` has 172
operations. Values in the workbook are Excel serial dates and raw decimals, while
an exported CSV may render them as text.

### Transactions (`Data` tab / source CSV)

| CSV header (workbook) | Accepted aliases | Target field | Rules |
| --- | --- | --- | --- |
| `Dia (mm/dd/yyyy)` | `date`, `fecha`, `dia` | `date` | serial or `m/d/yyyy` (sheets) / `dd/MM/yyyy` (source CSV) |
| `Ingreso` | `income`, `ingreso` | amount + type `income` | > 0; if `Gasto` also > 0 → `ambiguous_amount` |
| `Gasto` | `expense`, `gasto` | amount + type `expense` | > 0; MXN ≤ 2 dp |
| `Nota` | `note`, `nota`, `descripcion` | `note` | trim; ≤ 1000; blank → null |
| `Categoría del gasto` | `category`, `categoria`, `categoría` | `category_id` | resolve case-insensitively; blank → null; unknown → `unknown_category` (invalid, fixable in preview) |
| `Semana Inicio`…`Balance líquido` (H–N) | — | **ignored** | weekly summaries, never transactions |
| — | `custodian`, `custodio` | `custodian_id` | not in workbook; accepted only in source CSV |
| — | `from_custodian`, `to_custodian`, `type` | transfer fields | workbook has no transfers in `Data`; source CSV transfers must supply from+to, else `invalid_transfer` |

Each valid Data row becomes one `ImportedTransaction` with `currency = MXN`,
`custodian_id = NULL`, `custodian_to_id = NULL`, `source = import`. Blank category
is allowed (uncategorized). Income rows have no category.

### Investments (`Investing` tab / source CSV)

| CSV header (workbook) | Accepted aliases | Target field | Rules |
| --- | --- | --- | --- |
| `Fecha` | `date`, `fecha` | `date` | serial or date text (same rules) |
| `Activo` | `asset`, `asset_symbol`, `activo` | `asset_id` | resolve symbol upper-case; unknown → `unknown_asset` (invalid; catalog must contain it) |
| `Tipo` | `type`, `operation_type`, `tipo` | `op_type` | `Compra`→buy, `Venta`→sell, `Transferencia`→transfer, `Bonus`→bonus, `Rendimiento`→yield, `Ajuste de cuenta(s)`→adjustment, conversion rows→conversion_in/out; see special types |
| `Monto Fiat` | `fiat_amount`, `monto_fiat`, `monto fiat` | `fiat_amount` | MXN magnitude; `Venta` may be negative in the sheet → store absolute; buy must be ≥ 0 |
| `Monto (Cantidad)` | `quantity`, `cantidad`, `monto_cantidad` | `quantity` | absolute value for buy/sell/transfer/bonus/yield/conversions; **signed for adjustment**; ≤ 8 dp |
| `Precio Activo (USD)` | `price_usd`, `precio`, `precio_usd` | `price_usd` | optional; blank → null; used as recorded fact, not market data |
| `Custodio` | `custodian`, `custodio` | `custodian_id` / `custodian_to_id` | resolve alias; buy/sell unknown → null + warning; transfer destination unknown → invalid |
| `Comisión (USD)` | `fee_usd`, `comision`, `comisión` | `fee_usd` | blank/`-` → 0; must be ≥ 0 |
| `Notas` | `note`, `nota`, `notas` | `note` / transfer origin | trim; for transfers parse `Origen: <custodian>` (also `From:`) as origin |

Mapping decisions and special types:

- **Transfers** are one row: `custodian_id` = parsed `Origen:` (origin),
  `custodian_to_id` = `Custodio` (destination), quantity positive,
  `fiat_amount`/`price_usd` = null, fee optional, no category. Missing/unparseable
  origin, unknown origin/destination, or origin == destination →
  `missing_transfer_origin` / `invalid_transfer`.
- **Conversions** (e.g. sell USDT / buy ETH) import as two first-class rows:
  the disposed side is `conversion_out`, the acquired side is `conversion_in`.
  Both are excluded from contributions/cash flow. If the two rows share the same
  date and a detectable pairing note, they get a shared `conversion_id`; otherwise
  the rows are imported with `conversion_id = null` and an `unpaired_conversion`
  warning (accepted, not invalid). Automatic pairing may be assisted in the
  preview (open question) but pairing only affects grouping/realized-PNL display.
- **`Bonus`** and **`Rendimiento`** import as `bonus` / `yield` (zero cash cost,
  not a contribution; `yield` means reinvested yield). They are **not** rewritten
  to `buy`. A cash interest payment is a transaction, not an investment op.
- **`Ajuste de cuenta` / `Ajuste de cuentas`** imports as `adjustment` with a
  **signed** quantity (the sheet's sign is preserved) and a required reason
  (`note`, defaulting to the sheet label if empty). Zero quantity is invalid. This
  is a position correction, not the calculated-vs-real reconciliation flow
  (m2.6).
- **MXN** asset rows are imported as investment ops on the `MXN` fiat asset,
  matching the workbook.
- Price/quantity scale and historical valuation follow the price limitation above.

## Security

- **Owner scoping on every read and write:** all batch/row queries include
  `owner_id = actor.id`; inserts derive it from `AuthUser`. Foreign/nonexistent
  ids both return `404 import_not_found` (no existence oracle). `super_admin` gets
  no cross-owner access.
- **File handling:** hard size/row/column caps; extension + MIME + magic-byte
  checks; UTF-8 only; filename sanitized for display and never used as a path;
  raw bytes are discarded after parsing (only the hash, staged cell grid and
  normalised payloads persist, and all are cleared on confirm/cancel). No
  archive/ZIP/.xlsx parsing, no macros, no code execution.
- **Injection:** CSV cells are data; formulas are never evaluated, and the
  frontend renders notes as text (no `dangerouslySetInnerHTML`). When a future
  export is added, cells beginning with `=`, `+`, `-`, `@` are prefixed.
- **AI mapper secret (env-only):** `IMPORT_MAPPER_API_KEY` (+ base URL/model) is
  read from the environment, never logged, never serialized/returned, and redacted
  in traces. No live Sheets OAuth/API. Auth uses the existing bearer access token;
  these routes do not use cookie auth, so no CSRF token is required beyond the
  existing session model.
- **AI data minimisation (LOCKED):** the mapper receives only the dataset kind,
  the header strings and the canonical-field catalog. It never receives row
  values, amounts, notes, dates, categories, filenames, owner ids or file bytes.
  The response is schema-validated; the AI cannot write rows or bypass
  validation. Headers are treated as untrusted input (prompt-injection rules:
  ignore instructions inside header names; only return the JSON mapping). No live
  provider calls in unit/integration/CI tests (mocked HTTP only); a missing key or
  provider failure degrades to deterministic mapping, never to data loss.
- **Validation:** typed parser errors, domain invariants, target-feature
  validation through the write ports, and DB `CHECK`/unique constraints as the
  final guard. No mass assignment: `source`, `external_id`, `owner_id`, status and
  target ids are server-owned.
- **Audit (§8.4):** emit `import.uploaded`, `import.confirmed`,
  `import.cancelled` with actor id, batch id, counts, result and trace id. Never
  log the file bytes, raw rows, note text or amounts.
- **Rate limiting:** the global mutation limiter applies. The 5 MiB/20k-row cap
  bounds per-request work; no per-route limiter is added in this module.
- **Retention:** normalized payloads/batches are user financial data; only the
  owner can read them. Cleanup of old confirmed/cancelled batches is a retention
  policy item (open question), not a schema change.

## Tests (BDD — write first)

Layout: `apps/backend/tests/features/imports/{unit,integration,e2e}`, wired from
`tests/features.rs`. Unit tests use fixtures and fake writers; integration tests
use `#[sqlx::test]` against real MySQL. Fixtures live in
`apps/backend/tests/common/fixtures/imports/` and are derived from
`docs/examples/Gastos.xlsx` (not the whole workbook).

### Unit (parser/domain, no I/O)

- given a Data row `8/5/2024,300,0,x,,` when parsed then it is an income of
  `300.00 MXN` on `2024-08-05`.
- given a Data row `8/5/2024,0,145,Comida,Necesario` when parsed then it is an
  expense of `145.00` with category `Necesario`.
- given a Data CSV with columns H–N present when parsed then only A–F produce
  transactions and no weekly-summary rows are created (Topic 10).
- given `Ingreso` and `Gasto` both > 0 then `ambiguous_amount`.
- given `$ 1,000.00`, `1.234,56`, and `(24.00)` then `1000.00`, `1234.56`, and
  `-24.00` with no float; given `1,2345` on a money field then
  `ambiguous_number`.
- given a Data amount with > 2 dp then `amount_scale`; given a negative Data
  amount then `negative_amount`.
- given an Excel serial `45509` then `2024-08-05`; given `2024-02-30` then
  `invalid_date`; given `13/01/2026`/`01/13/2026` under the wrong template then
  the resolved template order wins (or `ambiguous_date` warning).
- given a blank category then the row is valid with `category_id = NULL`; given
  an unknown category then `unknown_category` and the row is invalid/fixable.
- given an Investing `Compra` with fiat `1000`, quantity `0.00057`, no price then
  a buy with `price_usd = NULL`.
- given an Investing `Venta` with quantity `-50` then a sell with quantity `50`
  and absolute fiat.
- given a `Transferencia` row with `Custodio=MEXC` and note
  `Origen: Phantom wallet` then one transfer with origin `Phantom` and
  destination `MEXC`; missing origin or same from/to → `missing_transfer_origin`
  / `invalid_transfer`.
- given `Bonus`/`Rendimiento` then `bonus`/`yield` (zero cost, not a
  contribution); given `Ajuste de cuenta` then a signed `adjustment` with a
  reason; given a conversion pair then `conversion_out`/`conversion_in` with a
  shared `conversion_id` when detectable, else an `unpaired_conversion` warning.
- given the same row parsed twice then the same `external_id`; given two
  identical rows then two distinct ids (occurrence suffix); changing the
  preview category does not change the id; reordering identical rows preserves
  the id multiset.
- given a duplicate `external_id` already in `transactions` or an earlier row in
  the batch then the row is `duplicate` and excluded by default.
- given `.xlsx`/ZIP magic, invalid UTF-8, > 5 MiB, or > 20k rows then
  `unsupported_file` / `parse_error` / `file_too_large` / `too_many_rows`.

### Header mapping (unit, no network)

- given workbook headers, when the deterministic matcher runs, then the alias
  catalog maps them and `mapping_source = deterministic` with no AI call.
- given unknown headers (`Fecha`, `Monto`, `Concepto`), when the AI mapper is
  enabled with a mocked response, then the proposal maps them and values are
  extracted **programmatically** from the named columns (the AI is never used to
  read values).
- given the mapper request, then its payload contains only the dataset kind and
  header names — never cell values, amounts, notes, dates or the filename.
- given the AI returns invalid JSON, an unknown header, or times out, then the
  deterministic proposal is kept, a `mapping_ai_failed` warning is recorded, and
  the upload still succeeds.
- given no `IMPORT_MAPPER_API_KEY`, then only the deterministic matcher runs.
- given a user mapping that omits a required field, references an out-of-range
  column, or assigns two exclusive fields to one column, then `invalid_mapping`.
- given a corrected mapping, when re-extraction runs, then every row is rebuilt
  from the staged cells and `external_id` is recomputed from the new values
  (pre-confirm only).

### Integration (`#[sqlx::test]`)

- given owner A uploads a Data fixture when parsed then a `pending_review` batch
  and its rows persist with `owner_id = A`; owner B GET/PATCH/confirm/cancel →
  404 (cross-owner isolation).
- given a pending batch with `mapping_source = ai`, when `PATCH /mapping`
  corrects a column, then `import_cells` is re-read, rows are re-extracted with
  the corrected values, statuses are recomputed, and `mapping_source` becomes
  `manual`/`hybrid`.
- given confirm or cancel, then the batch's `import_cells` staging rows are
  deleted (raw bytes were never stored).
- given a pending batch and an existing target row with the same `external_id`
  when previewed then the row is `duplicate` and excluded; confirm writes only
  the new rows.
- given a valid batch when confirmed then `transactions`/`investment_ops` rows
  exist with `source='import'`, `status='confirmed'`, the computed
  `external_id`, correct owner, and the transfer from/to shape.
- given the same file is uploaded again after confirm then preview marks all rows
  duplicates and confirm writes 0; given a second upload while a pending batch
  with the same `file_hash` exists then `409 duplicate_batch`.
- given a confirmed batch when confirm is called again then the same summary and
  no new target rows (idempotent); given a cancelled batch then confirm → 409
  `invalid_state`.
- given a batch with invalid rows when confirmed then valid rows import and the
  invalid rows are reported as rejected with stable codes; batch counts are
  consistent (`imported + duplicate + rejected ≤ total`).
- given selected transaction rows when `PATCH /rows` sets a category then it
  applies to exactly those rows, leaves `external_id` unchanged, and an unknown
  category returns `invalid_reference`; applying a category to an investment row
  returns `invalid_row`.
- given a transfer/sell that violates m1.3/m1.4 rules when confirmed then the row
  is rejected by the target domain (not silently written), and the batch reports
  it.
- given no bearer token then every import endpoint returns 401 problem+json.
- **UC-04 acceptance:** upload a fixture derived from the `Data` rows for
  **2025-09**; after confirm the monthly aggregate matches Dash-Ahorro row 9
  exactly: income **7,710.00**, real spending **3,086.76**, surplus
  **4,623.24**, difference **$0.00**. (A second month may be added; months that
  contain `Inversión`/savings contribution rows are excluded from this fixture
  because their exclusion from “Gasto real” is the Topic-9 dashboard rule, not an
  import rule — imports preserve the note and category so m1.6 can apply it.)

### E2E (Wave 4)

Playwright: upload a CSV → parsed → `/imports/[id]` review → bulk category →
confirm → totals/rejected rows → history shows `Confirmada`; discard a pending
batch; unsupported-file and duplicate-batch errors. Deferred to Wave 4 with the
frontend slice; the API contract here is the stable target.

## Tasks

- [ ] Write failing BDD unit/integration tests and fixture CSVs derived from the
      workbook (including the 2025-09 UC-04 totals).
- [ ] `0008_imports.sql` (three tables incl. `import_cells` staging, checks,
      owner FKs, unique keys, indexes).
- [ ] Domain: `ImportBatch`/`ImportRow`/`HeaderMapping`, enums, invariants,
      `ImportError`, stable `external_id` hashing.
- [ ] CSV parser adapter: cell-grid parsing, header-row detection, serial +
      locale dates, exact decimals, summary-column exclusion, transfer/custodian
      resolution, row error codes.
- [ ] Header mapping: deterministic alias matcher, optional OpenAI-compatible
      `HeaderMapper` adapter (headers-only, strict JSON, timeout, env key),
      `RowExtractor`, mapping persistence/cache and `PATCH /mapping` re-extract.
- [ ] Application: ports (`ImportBatchRepository`, `DuplicateChecker`, `CsvParser`,
      `HeaderMapper`, `RowExtractor`, `ImportCellStore`, `Clock`), `ImportService`
      use cases, per-row resumable confirm, staging cleanup.
- [ ] Shared write ports (`TransactionWriter`, `InvestmentOpWriter`) and the
      target-feature writer hooks (`create_from_import`,
      `create_operation_from_import`); wire in `main.rs`.
- [ ] Persistence adapters (owner-scoped, JSON payload mapping, duplicate lookup,
      counts recomputation).
- [ ] HTTP: multipart upload with body limits, DTOs (`deny_unknown_fields`),
      handlers, `From<ImportError> for AppError`, stable problem codes, audit.
- [ ] `Cargo.toml` additions (`csv`, Axum `multipart` feature, an HTTP client for
      the optional mapper) via the merge agent; `cargo sqlx prepare --workspace`;
      commit `.sqlx/`.
- [ ] Config/env additions (`IMPORT_MAPPER_*`) documented in `.env.example` by the
      merge agent; keys redacted from logs.
- [ ] Frontend slice: routes, typed API adapter + MSW mocks, domain schemas,
      components, states/copy.
- [ ] Run `cargo fmt --check`, `clippy -D warnings`, `cargo test --workspace`,
      frontend lint/typecheck/tests; update roadmap status (owner action).
- [ ] (Deferred) Playwright e2e in Wave 4.

## Acceptance criteria

- Upload, preview, bulk categorize/include, confirm, cancel and history all work
  owner-scoped; foreign resources return 404; no cross-owner leakage.
- Duplicate detection works in preview and confirm; re-import is idempotent and
  writes zero duplicates; `UNIQUE(owner_id, source, external_id)` is the final
  guard; import source is always `'import'`.
- Transfer rows map to the locked one-row `custodian_id` + `custodian_to_id`
  shape, or are flagged invalid in the preview; no import reaches into target
  adapters (writes go through the shared write ports).
- Parsing handles the workbook's serial/`m/d/yyyy` dates, `$ 1,000.00` and
  Spanish decimal formats, ignores Data summary columns H–N, and never uses
  floats.
- **No exact header format is required:** unknown headers are mapped by the
  deterministic matcher or the optional AI mapper; values are extracted
  programmatically; the user can correct the mapping in the preview and re-extract
  without re-uploading. The AI receives headers only (never row values); a
  missing key/provider failure degrades to deterministic mapping without failing
  the upload.
- The UC-04 fixture matches Dash-Ahorro monthly totals with difference **$0.00**.
- Historical valuation is never promised beyond recorded op prices / manual m1.5
  snapshots; unpriced assets remain `unpriced`, not zero.
- File limits and typed problem codes are enforced; `.xlsx` is rejected with
  guidance; no Sheets OAuth/API; the optional AI mapper key is env-only, never
  logged/returned, and exercised only through mocked HTTP in tests.
- `0008_imports.sql` applies cleanly after the earlier migrations; `.sqlx/` is
  committed; `SQLX_OFFLINE=true cargo check` works.
- `cargo fmt --check`, `clippy -D warnings`, `cargo test --workspace` green;
  frontend compiles against the typed adapter + MSW mocks with the documented
  states and Spanish copy.

## Frontend slice

Routes: `apps/frontend/src/app/(app)/imports/page.tsx` and
`apps/frontend/src/app/(app)/imports/[id]/page.tsx`. Feature module
`apps/frontend/src/features/imports/{domain,api,ui}`. Components follow Atomic
Design: import-specific presenters live in `features/imports/ui`, while a
reusable `FileDropzone` molecule lives in `components/molecules` for later reuse by
`/capture`:

- `components/molecules/file-dropzone.tsx` — `FileDropzone` (drag/drop +
  keyboard/tap input, accepted types/size copy from the API).
- `features/imports/ui/import-uploader.tsx` — `ImportUploader` (dropzone + template
  guidance + “Elegir archivo” + parsing spinner; disables a second upload).
- `features/imports/ui/import-history-list.tsx` — `ImportHistoryList`
  (`DataTable`/cards, filename, date, status `StatusBadge`, counts; empty state
  “Aún no importas archivos.”).
- `features/imports/ui/import-mapping-editor.tsx` — `ImportMappingEditor` (detected
  header row, canonical field → column selects, per-field AI confidence badges,
  “Reanalizar”/re-extract action, required-field blocking, `Alert` when the AI
  fallback was used). Optional component slots reuse `Select`/`Field`/`Badge`.
- `features/imports/ui/import-summary.tsx` — `ImportSummary` (`KpiGrid` of Nuevas
  / Duplicadas / Inválidas, totals after confirm).
- `features/imports/ui/import-review-table.tsx` — `ImportReviewTable`
  (`DataTable` + `Checkbox` + per-row `Select`; new/duplicate/invalid badges;
  bulk toolbar “Aplicar a las seleccionadas”).
- `features/imports/ui/import-confirm-bar.tsx` — sticky confirm/discard bar with
  exact count and `ConfirmDialog`.

`domain/`: TypeScript types mirroring the API DTOs, zod schemas for file selection
(extension/size), category/include patches and status labels; es-MX formatting for
dates/money; Spanish error→copy map. The backend remains authoritative.

`api/`: typed adapter `uploadImport(file, datasetKind, sourceKind?)` (multipart `FormData`;
never set `Content-Type` manually), `listImports`, `getImport(id, rowQuery)`,
`patchImportMapping(id, mapping)`, `patchImportRows`, `confirmImport`,
`cancelImport`. It uses the shared
authenticated fetch/`ApiError` client and `mocks.ts` MSW handlers (upload,
preview with new/duplicate/invalid rows, bulk patch, confirm totals + rejected,
duplicate-batch 409, unsupported-file, cancel, 401, empty history) until Wave 4.

Route behavior:

- `/imports`: `ListPageTemplate` + `PageHeader` + `ImportUploader` + guidance +
  `ImportHistoryList`; loading skeleton, empty state, upload error alert
  (unsupported type/size), parse error, navigate to `/imports/[id]` on `201`.
- `/imports/[id]`: `DetailPageTemplate` + `Breadcrumb` (“Importaciones /
  Revisar”) + `ImportSummary` + **`ImportMappingEditor`** + `ImportReviewTable` +
  bulk category toolbar + sticky confirm; loading table skeleton; missing
  required mapping fields disables confirm until the user corrects the mapping;
  “No valid rows” disables confirm;
  confirming `Progress`; confirmed totals with rejected rows and link to
  `/transactions`; already confirmed read-only; foreign/missing → 404; 409
  duplicate/invalid-state messages; discard confirm.
- Copy in Spanish from the design route (`Importar`, `Revisar importación`,
  `Nuevas`, `Duplicadas`, `Inválidas`, `Aplicar a las seleccionadas`,
  `Confirmar importación`, `Descartar`); identifiers English. Duplicate rows are
  excluded by default but can be forced per row.
- Responsive: table becomes cards on mobile; sticky confirm bar; accessible
  dropzone and `aria-live` for parse/confirm progress.

## Merge-agent additions (shared files; feature slices must not edit these)

- `apps/backend/src/features/mod.rs`: `pub mod imports;`.
- `apps/backend/src/shared/router.rs`: merge
  `features::imports::adapters::http::router()` into `api_v1()`.
- `apps/backend/src/shared/state.rs` + `main.rs`: add
  `pub imports: Arc<ImportService>`; construct it with the repositories, parser,
  clock and the two writer adapters; inject the writer adapters into the target
  services/app state.
- `apps/backend/src/shared/mod.rs`: export `application::ports`.
- `apps/backend/src/shared/application/ports/import_writer.rs` (new): value types
  and `TransactionWriter`/`InvestmentOpWriter` traits.
- `apps/backend/src/features/transactions/adapters/import_writer.rs` and the
  public `TransactionService::create_from_import` hook (coordinate with m1.3;
  m1.7 must not edit m1.3 domain internals).
- `apps/backend/src/features/investments/adapters/import_writer.rs` and the public
  `InvestmentsService::create_operation_from_import` hook (coordinate with m1.4).
- `apps/backend/Cargo.toml` / workspace: add the `csv` crate, the Axum `multipart`
  feature, and an HTTP client (e.g. `reqwest`, rustls) for the optional AI mapper;
  `sha2`, `hex`, `serde_json`, `rust_decimal`, `uuid`, `chrono` already exist.
- `.env.example` (docs/merge task only): document `IMPORT_MAPPER_PROVIDER`,
  `IMPORT_MAPPER_BASE_URL`, `IMPORT_MAPPER_API_KEY`, `IMPORT_MAPPER_MODEL`,
  `IMPORT_MAPPER_TIMEOUT_SECS` shapes; no real keys. The key is optional — the
  feature degrades to deterministic mapping.
- `.sqlx/`: regenerate and commit the offline cache.
- `apps/backend/tests/features.rs`: add the imports unit/integration `#[path]`
  modules.
- Frontend shared: extract/generalize the shared `lib/api/client.ts` so it supports
  `FormData` multipart bodies without forcing JSON/`Content-Type`; add MSW/Vitest
  dev dependencies/scripts if not already present; wire the `/imports` nav entry
  (route already exists in the navigation map); resolve conflicts in shared
  component files only. `app/(app)/imports/**` and `features/imports/**` are
  feature-owned.

## Deviations

- `import_rows_target_check` is enforced in the application, not the DB: MySQL 8.4
  rejects CHECK constraints on columns whose FKs use `ON DELETE SET NULL`.
- JSON-column access uses runtime `sqlx::query`/`query_as` (the workspace has no
  SQLx `json` feature and `.sqlx/` was merge-owned); the rest uses checked macros.
- `file_too_large` renders a real 413 through a feature-local HTTP wrapper because
  shared `AppError` has no 413 variant.
- Conversion pairing is heuristic (opposite rows on a conversion-marked date share
  a `conversion_id`); unpaired rows are accepted with a warning.
- `GET /imports/{id}` now also returns the detected `headers` (added during merge)
  so the mapping editor can map columns that the mapper missed; the UI only falls
  back to its upload-time cache if the field is absent.
- The AI mapper is optional: without `IMPORT_MAPPER_API_KEY` only the
  deterministic matcher runs. All AI tests use mocked HTTP; Playwright is deferred.

## Open questions

1. ~~Exact CSV export shape~~ **Resolved (locked):** no exact format is required.
   Header-row detection + deterministic/AI mapping handle arbitrary header names;
   the parser accepts serial, `m/d/yyyy`, `dd/MM/yyyy` and `d/m/yyyy` and still
   disambiguates day/month by dataset/source where possible (ambiguous values get
   a non-blocking warning).
2. **Transfer detection:** origin appears only in free-text `Notas`
   (`Origen: Phantom wallet`). Confirm all transfer rows follow this convention,
   the accepted aliases, and the policy when origin is missing/unknown.
3. **Category inference:** should unknown category names be rejected (chosen) or
   auto-created? Catalogs are super-admin-managed, so auto-create is not allowed
   today; confirm the UX for fixing many `unknown_category` rows.
4. ~~Special investment types~~ **Resolved (locked):** `Bonus`/`Rendimiento` →
   `bonus`/`yield`; `Ajuste de cuenta(s)` → signed `adjustment` with a reason;
   conversions → `conversion_out`/`conversion_in` rows (shared `conversion_id`
   when detectable, otherwise an `unpaired_conversion` warning). Reconciliation
   flow remains m2.6.
5. **Custodian aliases/missing catalog entries:** `Phantom wallet`/`Phantom`,
   `Bitso (Nvio)`, and `Binance` (not in the m1.2 seed). Confirm alias mapping and
   whether `Binance`/other names must be seeded or added by the super_admin. For
   buy/sell unknown custodians the plan leaves `custodian_id = NULL` with a
   warning; transfers are invalid.
6. **Savings/investment classification:** `Data` contains `Inversión` expenses
   (category `Cultura`) that Dash-Ahorro excludes from “Gasto real”. This is a
   Topic-9 dashboard rule, not an import rule; confirm how m1.6 identifies them
   (note vs a future category flag) so the UC-04 parity holds for all months.
7. **Batch/payload retention:** how long to keep confirmed/cancelled batches and
   normalized payloads, and whether to clear `payload` on confirm/cancel or run a
   periodic purge. Raw bytes are never stored.
8. **Duplicate-file UX:** reject only while a pending batch with the same hash
   exists (chosen) vs always returning `duplicate_batch`; confirm the message and
   whether a “force re-import” affordance is needed.
9. ~~Source CSV providers~~ **Resolved by generic mapping:** Mercado Pago/Bitso
   exports no longer need a hard-coded schema; the deterministic+AI mapper handles
   their headers. Provider sample files are still useful to grow the alias catalog
   and tune the AI prompt, but live provider APIs remain m2.1–m2.4.
10. **Direct `.xlsx` support / multi-sheet upload:** currently rejected (CSV only,
    one sheet per upload). Confirm this is acceptable or whether a later module
    should parse workbooks.
11. **Limits:** confirm 5 MiB, 20,000 rows, 64 columns, and 1,000 ids per bulk
    patch are the right MVP caps.
12. **Forced duplicates:** the design allows forcing a duplicate per row, but the
    target unique key makes it a no-op (skipped). Confirm the UX copy so users are
    not misled.
13. **Quantity/price locale ambiguity:** the chosen money-vs-quantity separator
    rules should be confirmed against real exports (especially `1.234` and
    `0.001`).
14. **AI mapper provider/model:** the default provider is OpenRouter
    (`https://openrouter.ai/api/v1`) via the OpenAI-compatible `IMPORT_MAPPER_*`
    settings; any OpenAI-compatible endpoint still works by overriding
    `IMPORT_MAPPER_BASE_URL`. The model has no hardcoded default and must be set
    (`IMPORT_MAPPER_MODEL`, e.g. `openai/gpt-4o-mini`) or the AI mapper stays
    disabled with a warning. Cost is one call per upload only when deterministic
    mapping is insufficient.
15. **Mapping cache:** keep an in-process/TTL cache or a DB table keyed by
    `(dataset_kind, header names)` to avoid repeat AI calls? Default: in-process
    bounded cache; no new table in m1.7.
