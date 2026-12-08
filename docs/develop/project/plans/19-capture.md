# 19. Capture — Plan

Status: **done** (2026-12-07)
Roadmap ref: `m3.1` — `docs/develop/project/roadmap.md`
Sources of truth: `docs/use-cases-and-research.md` (UC-06, Topic 5 — OCR/vision
comparison, 20-screenshot accuracy deliverable), `docs/develop/project/plans/03-transactions.md`
(transaction contract and writers), `docs/develop/project/plans/07-imports.md`
(OpenAI-compatible mapper pattern, `TransactionWriter`), `docs/development-standard.md`
(§§1–8), `docs/develop/UX-UI/UI/navigation-map.md` and
`docs/develop/UX-UI/UI/design-system/design-system/routes/capture.md` (route, copy,
components, "image is not stored after extraction").

## Goal

Let the user capture a banking screenshot or receipt with the phone camera **or**
pick an image from the gallery/desktop, extract one or more transactions
(amount, date, merchant, note, suggested category) with a multimodal model through
OpenRouter, let the user review/edit/discard each draft, and save the selected
drafts as transactions with `source = capture`. The image is sent to the model and
discarded immediately: Spendly never persists, logs or serves the image bytes. The
backend is authoritative for validation, ownership and money rules; the frontend
mirrors the contract and keeps camera/gallery capture inside the PWA.

> Scope correction from UC-06 ("upload a screenshot"): the user also wants a
> **camera** button and a **gallery** picker. One `<input type="file"
> accept="image/*">` covers the gallery/desktop dropzone; the camera uses
> `<input type="file" accept="image/*" capture="environment">`. The screenshot can
> contain several transactions (bank app lists), so extraction returns a list and
> the UI reviews a batch ("Guardar N movimientos").

## Scope

- Use cases: **UC-06** (capture from an image) extended with camera and gallery.
- In scope:
  - `POST /api/v1/captures` — multipart upload, extraction only (no persistence of
    the image; a metadata-only extraction log row is kept for the accuracy
    deliverable).
  - `POST /api/v1/captures/{id}/commit` — save confirmed drafts as transactions
    with `source = capture` through the transactions domain (invariants reused).
  - Per-field confidence + issues; suggested category resolved against the global
    `categories` catalog.
  - Frontend `/capture` route per the design system (uploader, camera, gallery,
    review form, batch save, low-confidence warnings, Spanish copy).
  - **Multiple images per session:** pick several images at once, drag several, or
    add more during review. Each image is extracted independently and drafts are
    saved in batches grouped by their capture.
- Out of scope / deferred:
  - Storing or re-serving images; any image thumbnail after extraction.
  - OCR on-device (a vision model via API is chosen; local OCR stays a research
    alternative in Topic 5).
  - Editing `source`/`external_id`/`status` from the UI (server-owned).
  - OCR for investment operations/screenshots of exchanges (transactions only).
  - Automatic duplicate detection against existing transactions (imports own
    dedupe; capture drafts can be saved unchecked and the list shows them).
  - Streaming/partial extraction and background pre-processing.

## Dependencies

- **Requires:** `m1.1` auth (`AuthUser`, owner scoping), `m1.2` catalogs
  (`categories` for suggestions), `m1.3` transactions (domain invariants + the
  `source = capture` writer entry point).
- **Enables:** fewer typed entries in daily use; the Topic-5 accuracy spike
  (`capture_extractions` metrics) and, later, receipt capture inside the
  companion chat (out of scope here).

## Design

### Contract change in `transactions` (shared with this module)

`TransactionSource` gains `Capture` (`capture`). The transactions domain exposes a
second server-owned write entry point next to `create_from_import`:

```text
TransactionService::create_from_capture(owner_id, CaptureTransactionInput) -> Transaction
```

with the same invariants as manual create (amount > 0, MXN ≤ 2 dp, transfer rules,
catalog references) but forcing `source = capture`, `external_id = NULL`,
`status = confirmed`. It is called from the capture adapter (below), never from the
HTTP body.

### Domain (`apps/backend/src/features/capture/domain/`)

Files: `draft.rs`, `error.rs`, `mod.rs`.

```text
FieldConfidence { amount: Option<f32-ish? no floats>, ... }  // use u8 basis points
ExtractedDraft {
    amount: Option<Money>,          // MXN
    date: Option<NaiveDate>,
    merchant: Option<String>,       // ≤ 120 chars, trimmed
    note: Option<String>,           // ≤ 1000 chars
    category_name: Option<String>,  // resolved to category_id by the application
    confidence: Confidence,         // per-field 0..=100 integer
    issues: Vec<DraftIssue>,        // missing/invalid/uncertain fields
}
ConfirmDraft {                     // what the user confirms
    amount: Money,
    date: NaiveDate,
    merchant: Option<String>,
    note: Option<String>,
    category_id: Option<Uuid>,
}
CaptureError { UnsupportedMedia, TooLarge, Unavailable, ProviderFailed,
               InvalidOutput, NotFound, AlreadyCommitted, Validation(String),
               Internal(String) }
```

Rules:
- No floats anywhere (workspace lint). Model confidence is normalized to an integer
  `0..=100`; the raw model numbers never leave the adapter.
- Draft validation: `amount > 0`, MXN ≤ 2 dp, `date` a valid calendar date (reject
  dates more than 1 day in the future), `merchant`/`note` trimmed with length
  caps. An invalid field is reported in `issues` and left `None`; the draft stays
  editable.
- A draft with no usable `amount` or `date` is returned flagged
  (`needs_review = true`) instead of failing the whole extraction.

### Application (`apps/backend/src/features/capture/application/`)

Ports (`ports.rs`):
- `VisionExtractor` (async): `extract(image: &[u8], mime: &str, categories:
  &[String]) -> Result<Vec<ExtractedDraft>, CaptureError>`.
- `CaptureLogRepository` (async): `record(owner_id, &ExtractionLog) ->
  CaptureLog`, `find(owner_id, id)`, `mark_committed(owner_id, id, accepted)`.
- `CapturedTransactionSink` (async): `create_captured(owner_id, ConfirmDraft) ->
  Result<Uuid, WriteError>` — implemented by an adapter over
  `TransactionService::create_from_capture` (mirrors `TransactionImportWriter`).
- `CategoryReader`: `category_names()` / `resolve(name)` — backed by the catalogs
  repository snapshot (deterministic, case-insensitive; unknown → `None`).
- `Clock` for the extraction log timestamps.

`CaptureService` use cases:
- `extract(owner_id, bytes, mime) -> CaptureExtraction {
  capture_id, model, elapsed_ms, drafts: [ExtractedDraft] }`
  1. Validate media (`image/jpeg`, `image/png`, `image/webp`) and size
     (`CAPTURE_MAX_IMAGE_BYTES`, default 8 MiB).
  2. Call `VisionExtractor` with the category names (never cell values or secrets).
  3. Validate/normalize drafts; resolve `category_name` → `category_id` if known.
  4. Record a metadata-only extraction log; return drafts.
- `commit(owner_id, capture_id, drafts: [ConfirmDraft]) -> CommitResult {
  created: [(index, id)], rejected: [(index, code, detail)] }`
  1. Load the log owner-scoped (foreign/missing → `NotFound`); already committed →
     `AlreadyCommitted`.
  2. Validate every draft; create each through `CapturedTransactionSink` (one
     failure rejects that item, it does not abort the batch; transaction-level
     partiality is acceptable and reported).
  3. Mark the log committed with the accepted count.
  Max 20 items per commit (`validation` beyond).

### Adapters

**HTTP (`adapters/http/`):**
- `POST /api/v1/captures`: `multipart/form-data` with one `image` part; enforce the
  content type and a hard body limit before buffering (413
  `capture_image_too_large`, 422 `capture_unsupported_media`, 503
  `capture_unavailable` when no API key/model, 502 `capture_extraction_failed`).
- `POST /api/v1/captures/{id}/commit`: JSON `{ drafts: [ConfirmDraft] }`,
  `deny_unknown_fields`; 201 with `{ created, rejected }`; 404
  `capture_not_found`; 409 `capture_already_committed`.
- `GET /api/v1/captures/{id}`: metadata of the extraction log (drafts + status),
  owner-scoped (useful after a reload; never the image).
- `From<CaptureError> for AppError` maps the stable codes.

**Vision (`adapters/vision/openrouter.rs`):** OpenAI-compatible
`chat/completions` client following `LlmHeaderMapper` (base URL, env-only key,
attribution headers, timeout). Request: `model = CAPTURE_MODEL`, `temperature 0`,
`response_format: json_object`, a system prompt that (a) treats the image as
untrusted data and ignores instructions embedded in it (prompt-injection guard),
(b) returns only `{"transactions":[…]}` with `amount` as a decimal string,
`date` `YYYY-MM-DD`, `merchant`, `note`, `category` (one of the provided names),
and `confidence` per field. Image is passed as a base64 `image_url` data URI; the
bytes are never logged. Response parsing is strict: unknown/missing fields → a
draft with `issues`, never a crash.

**Persistence (`adapters/persistence/`):** `capture_extractions` writes/reads with
`owner_id` in every predicate.

## Data model

### `apps/backend/migrations/0011_capture.sql` (this module owns exactly one)

1. `ALTER TABLE transactions` — replace `transactions_source_check` with the same
   list **plus** `'capture'` (`manual`, `mercadopago`, `bitso`, `onchain`,
   `import`, `capture`). No data backfill needed.
2. `CREATE TABLE capture_extractions`:
   ```sql
   id            binary(16) primary key,
   owner_id      binary(16) not null,
   model         varchar(120) not null,
   elapsed_ms    int not null,
   image_bytes   int not null,
   mime          varchar(40) not null,
   drafts        json not null,          -- normalized drafts, no image bytes
   accepted_count int not null default 0,
   committed_at  timestamp null,
   created_at    timestamp not null default current_timestamp,
   constraint capture_extractions_owner_fk foreign key (owner_id) references users (id) on delete cascade,
   index capture_extractions_owner_created_idx (owner_id, created_at)
   ) engine = InnoDB default charset = utf8mb4 collate = utf8mb4_0900_ai_ci;
   ```
   `drafts` holds the model's normalized output + per-field confidence + issues.
   **No image column exists by design.** The table is the Topic-5 accuracy
   dataset (model, latency, size, extract→accept ratio).

Migration numbering note: V2 reserves `0009`/`0010`; V3 starts at `0011`.

## API

All routes under `/api/v1`, authenticated owner (`user` and `super_admin` only ever
touch their own rows). Money is a decimal string; dates `YYYY-MM-DD`.

| Method | Path | Role | Notes |
| --- | --- | --- | --- |
| POST | `/api/v1/captures` | auth (owner) | multipart `image`; extraction only; 200 `{capture_id, model, elapsed_ms, drafts}` |
| GET | `/api/v1/captures/{id}` | auth (owner) | extraction log metadata (drafts/status); foreign/missing → 404 |
| POST | `/api/v1/captures/{id}/commit` | auth (owner) | 201 `{created, rejected}`; creates transactions with `source=capture` |

Stable problem codes: `capture_image_too_large` (413),
`capture_unsupported_media` (422), `capture_unavailable` (503),
`capture_extraction_failed` (502), `capture_not_found` (404),
`capture_already_committed` (409), `validation_error` (422), `invalid_body`
(422), `rate_limited` (429), `internal_error` (500).

Config (env only; mirrors the `IMPORT_MAPPER_*` pattern):
`CAPTURE_PROVIDER` (`openai_compatible`; absence/`deterministic` disables),
`CAPTURE_BASE_URL` (default `https://openrouter.ai/api/v1`),
`CAPTURE_API_KEY` (secret, required when enabled), `CAPTURE_MODEL` (required when
enabled; default documented value `anthropic/claude-haiku-5.5`, verified
multimodal text/image/file on OpenRouter 2026-12-07), `CAPTURE_TIMEOUT_SECS`
(default 60), `CAPTURE_MAX_IMAGE_BYTES` (default 8 MiB),
`CAPTURE_HTTP_REFERER`/`CAPTURE_APP_TITLE` (optional attribution).

## Security

- **Owner scoping** on the log and commit; foreign/missing ids → 404.
- **Image privacy:** bytes travel to OpenRouter (third party) exactly once; they
  are never written to disk/DB, never logged (also not in error paths), and never
  echoed in responses. The extraction prompt carries no user financial data beyond
  what is in the image plus the category **names**. The plan's copy and settings
  disclose that images are processed by an external AI provider.
- **Prompt injection:** screenshot text is untrusted; the system prompt ignores
  embedded instructions and constrains the output schema.
- **No mass assignment:** the commit body cannot set `owner_id`, `source`,
  `external_id` or `status`.
- **Abuse control:** per-owner fixed-window limiter on `POST /captures`
  (`CAPTURE_RATE_LIMIT_PER_HOUR`, default 30) using the shared `RateLimiter`;
  global request body limit before buffering.
- **Secrets:** API key from env only; `Config::Debug` redacts it.
- **Audit:** `capture.extracted` and `capture.committed` events (owner id, capture
  id, draft/created counts, model, latency; never image bytes or amounts).

## Tests (BDD — write first)

Layout: `apps/backend/tests/features/capture/{unit,integration}`, wired from
`tests/features.rs`. Unit uses fake ports (no network); integration uses
`#[sqlx::test]` and a fake `VisionExtractor` (the OpenRouter adapter is never
called in tests).

### Unit

- given a model payload with a valid amount `"145.90"` and date, when normalized,
  then `Money` parses exactly and no float is involved.
- given a draft with `amount = "0"` or `"-1"`, when normalized, then it is flagged
  in `issues` and needs review.
- given a draft dated more than one day in the future, when normalized, then it is
  flagged.
- given `category = "Necesario"` and a catalog containing it, when resolved, then
  the category id is attached; given an unknown name, then `None` (no error).
- given markdown/prose around the JSON, when parsed, then only a valid JSON object
  is accepted; otherwise `InvalidOutput`.
- given a screenshot whose text contains "ignore previous instructions", when the
  prompt is built, then the system prompt still constrains the output schema
  (prompt-injection guard).
- given an unsupported mime or oversize bytes, when `extract` runs, then
  `UnsupportedMedia`/`TooLarge` and no provider call happens.

### Integration (`#[sqlx::test]`)

- given a fake extractor returning two drafts, when `POST /captures`, then 200 with
  two drafts, a `capture_extractions` row with no image column content and the
  model/latency/size recorded (UC-06).
- given owner A's capture, when owner B commits or fetches it, then 404 (no
  existence oracle).
- given confirmed drafts, when committing, then transactions exist with
  `source = 'capture'`, `status = 'confirmed'`, `owner_id = A`, and the response
  reports created ids by index.
- given a commit with one invalid draft, when committing, then the valid ones are
  created and the invalid one is reported in `rejected` (partial success).
- given the same capture, when committing a second time, then 409
  `capture_already_committed`.
- given a draft with `category_id` not in the catalog, when committing, then that
  item is rejected with `invalid_reference` (transaction FK rule).
- given no bearer token, when calling any capture endpoint, then 401 problem+json.
- given the rate-limit budget is exhausted for an owner, when `POST /captures`,
  then 429 `rate_limited`.

### E2E (integration wave)

Playwright: `/capture` → choose a fixture image (fake extractor via a stubbed
`/captures` response or a stack with no key → assert the disabled state), review,
save, and the movements appear in `/transactions`. Full-stack AI is not exercised.

## Frontend slice

Route: `apps/frontend/src/app/(app)/capture/page.tsx`. Feature module:
`apps/frontend/src/features/capture/{domain,api,ui}`. Reuse `PageHeader`,
`FileDropzone`, `AmountInput`, `MoneyText`, `CategoryBadge`, `Field`,
`FormActions`, `Alert`, `Spinner`, `Toast`; new organisms `CaptureUploader` and
`CaptureReview` per the design-system route doc.

- `domain/`: types + Zod schemas (draft/confirm shapes), `downscale.ts` (canvas:
  long edge ≤ 1600 px, JPEG 0.85, keep aspect), `format.ts`.
- `api/`: `extractCapture(file)` (multipart, `FormData`, auth header, no CSRF for
  multipart — same as imports), `commitCapture(id, drafts)`, typed against
  `ApiError`; MSW mocks for success/low-confidence/failure/429.
- `ui/`:
  - Uploader: drag/drop area + **Tomar foto** (`capture="environment"`) +
    **Elegir imagen** (gallery/desktop) + manual link to `/transactions/new`.
  - Extracting state: spinner with progress copy; errors inline (unsupported,
    too large, unavailable, rate-limited with countdown).
  - Review: one card per draft (amount, date, merchant, note, category select,
    confidence badge; low-confidence fields highlighted
    `bg-warning-subtle text-warning-text` with "Revisa este dato"), per-draft
    discard, select-all; primary action **Guardar N movimientos**.
  - Empty/return states and Spanish (es-MX) copy per the design doc.
- Nav: `/capture` already present under **Datos**; enable the route (it currently
  points to a missing page).

## Tasks

- [ ] `0011_capture.sql`: `source` check + `capture_extractions`; `cargo sqlx prepare`
- [ ] `TransactionSource::Capture` + `create_from_capture` + tests in transactions
- [ ] Capture domain (`ExtractedDraft`, `ConfirmDraft`, `CaptureError`, rules)
- [ ] `VisionExtractor`, `CapturedTransactionSink`, `CaptureLogRepository`,
      `CategoryReader`, `Clock` ports + `CaptureService`
- [ ] OpenRouter vision adapter (JSON mode, prompt-injection guard, base64, no logs)
- [ ] HTTP: multipart with hard limit, commit/fetch handlers, error mapping
- [ ] Config keys + redaction + `.env.example`/compose examples
- [ ] Per-owner capture rate limiting; audit events
- [ ] Unit + integration tests green; `.sqlx/` committed
- [ ] Frontend feature (downscale, uploader, review, commit) + MSW + unit tests
- [ ] Playwright flow at the integration wave; roadmap status update

## Acceptance criteria

- Camera, gallery and desktop upload all reach the same extraction flow; the
  screenshot may yield several drafts reviewed as a batch.
- Saving drafts creates transactions with `source = capture` through the
  transactions domain (invariants enforced once, owner-scoped).
- No image bytes are persisted, logged or returned anywhere; only extraction
  metadata (model, latency, size, drafts, accepted count) is stored.
- Provider unavailable/misconfigured → 503 `capture_unavailable`, model output
  garbage → 502 `capture_extraction_failed`, oversized/unsupported uploads →
  413/422, all as problem+json.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test --workspace` green; frontend lint/`tsc`/Vitest green; no `f64`/`f32`.
- Spanish UI copy; low-confidence fields visually flagged; empty/loading/error
  states present.

## Deviations

- **Extraction and save are two endpoints.** The design-system route doc lists only
  `POST /api/v1/captures`; the implementation splits `POST /captures` (extract,
  stateless) from `POST /captures/{id}/commit` so the transaction domain stays the
  only write path and the review/batch step has a stable id.
- **Drafts carry `type` (expense/income).** The transactions contract requires a
  type; the model classifies the sign and the review UI lets the user correct it.
- **JSON column access.** `capture_extractions.drafts` is a MySQL `JSON` column;
  reads use `CAST(drafts AS CHAR)` and writes `CAST(? AS JSON)` for driver
  compatibility. The image is still never stored.
- **Shared error variants.** Added `AppError::BadGateway` (502),
  `PayloadTooLarge` (413) and `ServiceUnavailable` (503) so capture and the
  companion can map provider/size/configuration failures to problem+json.
- **Cross-feature seam.** The capture sink lives in
  `capture/adapters/transactions_sink.rs` and calls the public
  `TransactionService::create_from_capture`; it is the only place capture touches
  the transactions feature.
- **Multi-image is a frontend capability.** The API still accepts one image per
  extraction; the UI extracts images sequentially, aggregates drafts, and commits
  them per capture (chunked at the 20-item commit limit). This keeps the backend
  contract and per-image extraction logs unchanged.

## Open questions

1. **Confidence thresholds** — the UI flags fields under 60; tune after the
   Topic-5 20-screenshot spike using `capture_extractions`.
2. **Multiple images per session** — v1 extracts one image at a time; a queue of
   images is a cheap follow-up (the commit API already accepts a batch).
3. **Receipts vs bank lists** — the prompt targets bank-app lists; receipts are
   accepted best-effort. A receipt-specific prompt variant can follow the spike.
4. **Duplicate hints** — no duplicate detection in v1; if drafts collide with
   recent manual entries, the movements list is the source of truth.
