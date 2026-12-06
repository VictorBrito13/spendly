# Mercado Pago — Read-only integration research

Status: **research complete** (2026-12-05)
Topic: `docs/use-cases-and-research.md` Topic 1 (Mercado Pago)
Scope: Spendly V2, UC-10/13/14/15. Personal Mercado Pago Mexico account,
read-only, no money movement, no card data.

## Verdict

Use a **report-first, read-only** integration:

1. **Primary ledger:** OAuth 2.0 authorization code + the **“Todas las
   transacciones” / Account money report** (`/v1/account/settlement_report`),
   generated in ≤60-day windows, downloaded as CSV, parsed and deduplicated.
2. **Enrichment only:** `GET /v1/payments/search` for payment detail and
   webhook-triggered refreshes; it is not a complete ledger.
3. **Fallback/onboarding:** CSV upload of the same report, plus the panel’s
   “Estado de cuenta”/card statement for history the API does not cover.
4. **Never** use the Released money report as the spending ledger; it is a
   seller settlement view and double-counts against all transactions.

Treat transfers conservatively: only `WITHDRAWAL`/`PAYOUT` and their cancels
are deterministic transfers. Ambiguous inbound SPEI goes to `pending` review,
never straight to income.

Confidence: **high** on app creation, OAuth and report mechanics; **medium** on
how completely a pure personal account is covered; **low** on card purchases and
yields by API. Spike with the user’s own account before committing.

## 1. Can a personal account create an app? Auth options

**Yes, the developer panel is open to ordinary Mercado Pago accounts.** The
getting-started page only requires a Mercado Pago or Mercado Libre account;
creating an application may ask for identity re-verification, and production
credentials are activated from the panel. The developer terms address “any
person” acting as a developer. What is **not** documented is whether a pure
personal (PF, no commerce) account can activate production credentials *and*
receive full report data; the docs are seller-oriented. See §9.

| Option | Lifetime | Use in Spendly |
|---|---|---|
| Panel access token (`APP_USR-...`) | No documented expiry; revoked on password/app changes | Single-account spike only |
| OAuth authorization code | Code 10 min; access token 180 days; refresh token 6 months, rotating | **Production, multi-user** |
| OAuth refresh token | New access token 180 days; re-store the new refresh token | Scheduled refresh + reconnect |
| Client credentials | 6 hours | **Do not use**: application-only, not the user’s account |

OAuth access tokens expire after **180 days**; refresh requires `offline_access`
and returns a new refresh token that must replace the old one. Token endpoint:
`POST https://api.mercadopago.com/oauth/token`. The OpenAPI lists scopes `read`,
`write`, `offline_access`; whether MP enforces a truly read-only scope is
**unverified**, so assume the token can write. Store each user’s refresh token
encrypted in `sync_sources.encrypted_config`, bound to `owner_id`; never share a
panel token across users.

## 2. Capability matrix

| Capability | Personal account? | Limits | Spendly use |
|---|---|---|---|
| `GET /v1/payments/search` | Documented; coverage unverified | Last **12 months**; `limit` 50 max; `offset` 10,000 max; range <365 days; filters: status, external_reference, payer/collector, payment type | Enrich payment rows |
| All transactions report | Likely; verify | Payments, transfers, charges, refunds; CSV/XLSX; **60 days/request**; async | **Primary ledger** |
| Released money report | Seller-oriented | Available-balance composition; 60-day windows | Reconciliation only |
| Account balance | Legacy only | Old `/users/{id}/mercadopago_account/balance`; not found in current reference | Optional snapshot |
| Transfers / SPEI | Visible as movements | `WITHDRAWAL`, `PAYOUT`, `WITHDRAWAL_CANCEL`, `bank_transfer` | Map to `transfer` |
| Card purchases | Partial/unverified | “Pagos realizados” may appear; credit-card purchases outside the balance may only be in the card statement | CSV fallback |
| Yields | Exists, API unverified | Yield products exist; panel “Informe de rendimientos” | Income; CSV fallback |
| Bill payments/top-ups | Likely visible | No dedicated API; likely payment/charge rows | Expense or transfer |
| Webhooks | Yes, no movement topic | `payment`, `orders`, subscriptions, chargebacks, `mp-connect`; report-ready is separate | Trigger sync |
| OAuth | Yes | Authorization code + refresh | Production connection |

The API exposes `/v1/account/settlement_report` and `/v1/account/release_report`.
Naming is confusing: **`settlement_report` is “Todas las transacciones”**;
`release_report` is Released money (settlement/liquidaciones). Released money
uses a different schema (`DATE`, `RECORD_TYPE`, `NET_CREDIT_AMOUNT`,
`NET_DEBIT_AMOUNT`, `GROSS_AMOUNT`, fees), so do not share the parser.

## 3. Endpoint examples

```http
GET /v1/payments/search?sort=date_created&criteria=desc&range=date_created
    &begin_date=2026-11-01T00:00:00Z&end_date=2026-12-01T00:00:00Z
    &limit=50&offset=0
Authorization: Bearer <ACCESS_TOKEN>
```

```http
POST /v1/account/settlement_report
Authorization: Bearer <ACCESS_TOKEN>
Content-Type: application/json

{"begin_date":"2026-10-01T00:00:00Z","end_date":"2026-11-30T00:00:00Z"}
```

```http
202 Accepted
{"id":"task_abc123","status":"pending","begin_date":"...","end_date":"..."}

GET /v1/account/settlement_report/task/{task_id}
GET /v1/account/settlement_report/{file_name}
```

Report tasks move through `pending` → `in_progress` → `done`/`failed` per the
OpenAPI, with a `download_url` when done. The list/search endpoints are
paginated; the CSV itself is not.

## 4. Report columns and mapping

The report has 40+ configurable columns. Configure only what Spendly needs
(less PII, smaller files). Report timestamps are configurable; the default is
GMT-4, while API date selection is UTC. The per-request limit is **60 days**;
total historical lookback is undocumented, so backfill in windows and use CSV
for older data.

| MP column | Spendly mapping |
|---|---|
| `SOURCE_ID` | Base of `external_id` |
| `TRANSACTION_TYPE` | Income/expense/transfer driver |
| `SETTLEMENT_NET_AMOUNT` | **Signed cash impact** (amount + direction) |
| `TRANSACTION_AMOUNT` | Gross; note only, never double count |
| `TRANSACTION_CURRENCY`, `SETTLEMENT_CURRENCY` | `transactions.currency`; MX is MXN |
| `TRANSACTION_DATE`, `SETTLEMENT_DATE` | `transactions.date`; settlement date in metadata |
| `PAYMENT_METHOD_TYPE` | Transfer vs expense hint |
| `DESCRIPTION`, `EXTERNAL_REFERENCE` | `note`; merchant extraction |
| `FEE_AMOUNT`, `MKP_FEE_AMOUNT` | Note only; net already includes them |
| `PAY_BANK_TRANSFER_ID`, `AVK_ID` | Own-account / cross-source matching |
| `CARD_INITIAL_NUMBER`, `LAST_FOUR_DIGITS` | **Drop; never store** |

Mapping rules:

- `source='mercadopago'`, `status='confirmed'` after validation (only approved
  movements appear).
- Store `amount = abs(SETTLEMENT_NET_AMOUNT)`. Positive net → `income` unless a
  transfer/refund; negative net → `expense` unless a transfer.
- `REFUND`/`CASHBACK`: positive → income or expense reduction; negative →
  expense. Link the original `SOURCE_ID`. `CHARGEBACK`/`DISPUTE`: negative →
  expense; positive reversal → income.
- Fees are embedded in the net; do not create a separate fee expense unless the
  app also records gross, or the fee is double counted.
- `investment_ops`: almost never from MP; the report has no fund buys/sells.
  Yields are cash income; an MP→Bitso transfer is a `transfer`, and Bitso trades
  create the `investment_ops`.
- `external_id`: `mp:{SOURCE_ID}:{TRANSACTION_TYPE}`. `SOURCE_ID` can repeat
  across a payment and its refund, so type is required. If empty, hash
  `TRANSACTION_DATE|TRANSACTION_TYPE|SETTLEMENT_NET_AMOUNT|DESCRIPTION`.
- `balance_snapshots`: no reliable public balance API; derive from opening
  balance + signed rows or enter manually.

### Timezone and currency

Mexico City is UTC-6 (no DST), while the report default is GMT-4. Set
`display_timezone` to `America/Mexico_City` or `GMT-06`, and **verify the CSV**
because the official pages conflict. Request windows in UTC, parse each
timestamp’s offset, convert to Mexico City, and store the local date. MX reports
are MXN; convert USD rows with Spendly’s day FX and keep the original note.

## 5. Sync strategy

| Phase | Trigger | Window | Notes |
|---|---|---|---|
| Backfill | User connects OAuth | Last 24 months in 60-day windows | ~12 reports; run sequentially; older history via CSV |
| Incremental | Daily cron (America/Mexico_City) | `[watermark − 7 days, now]` | Overlap catches late settlements; ≤60 days |
| Safety re-scan | Monthly | Last 90 days, 3 windows | Late refunds/chargebacks can reference old payments |
| Event | Report-ready webhook | Generated window | Download and parse; cron is the fallback |
| Enrichment | `payment` webhook | Single payment | `GET /v1/payments/{id}`; never the only source |

Operational rules:

- Persist `last_successful_end` per source; advance it only after the report is
  fully parsed and written.
- Upsert on `UNIQUE(owner_id, source, external_id)`; never delete on re-sync.
- Track processed `file_name`/task ID and a raw-CSV hash to avoid reprocessing.
- Generate one report at a time. Creation is async and may take minutes to
  hours; do not retry the POST blindly. Check list/search first, then poll with
  backoff.
- For `payments/search`, split the date range beyond offset 10,000 instead of
  paging deeper.
- Keep rows `pending` during parsing; promote to `confirmed` after required
  columns and currency validate. Quarantine malformed rows in `sync_runs.details`.

Handle explicitly: 401/403 after expiry or revocation; 429 with `Retry-After`;
stuck/`failed` tasks; empty CSV (normal for test accounts); >60-day windows;
expired files; duplicate rows across overlaps; late refunds/chargebacks;
timezone shifts; changed columns/header language; missing `SOURCE_ID`; missing
card purchases or yields; OAuth refresh races.

## 6. Internal-transfer detection

Spendly must never count a transfer as spending or income. Use three tiers:

1. **Deterministic:** `TRANSACTION_TYPE` in `WITHDRAWAL`, `PAYOUT`,
   `WITHDRAWAL_CANCEL`. These move money in/out of the MP balance; they are not
   consumption.
2. **Probable:** `PAYMENT_METHOD_TYPE = bank_transfer` or `available_money` and
   the counterparty matches a saved own account/CLABE. `PAY_BANK_TRANSFER_ID`
   and `AVK_ID` may fingerprint it, but their contents are **unverified**.
3. **Ambiguous:** any other inbound `bank_transfer`, MP user-to-user transfer,
   or top-up. Incoming SPEI can be salary, a refund, or an own-bank transfer.
   Default to `status='pending'` with a suggested `type='transfer'`; require
   user confirmation or a saved-account match.

Cross-source pairing is the strongest signal. Match an MP withdrawal with a
Bitso deposit or bank inflow by amount and date (±2 days), then create one
transfer: `custodian_id = Mercado Pago`, `custodian_to_id = Bitso` (or the bank),
`source='mercadopago'`, and mark the counterpart reconciled. If the destination
is unknown, use a generic “external” custodian rather than inventing one.

The report has no clear counterparty field, so do not infer “own account” from
“transferencia” alone.

## 7. Rate limits, sandbox, ToS

**Rate limits.** No canonical numeric limit is published. The OpenAPI documents
429 + `Retry-After`, and the 2026 changelog records 429 `usage_quota_exceeded`
for Orders. A third-party profile lists ~25 req/s default and ~60 req/min for
search; **not official**. Design for ~1 req/s, sequential report generation,
backoff with jitter, and honor `Retry-After`.

**Sandbox.** Test accounts (up to 15) and test credentials exist, but reports for
test accounts are **empty by design**. The pipeline cannot be end-to-end tested
there; use a small production account plus CSV fixtures.

**ToS/legal.** The Mexico Developer Terms (2024-08-14) grant a limited,
revocable licence. The developer is **data processor** and the MP user is **data
controller**; processing must follow the user’s instructions and data-protection
law. Credentials are confidential, MP may revoke access, and Spendly needs a
privacy policy, retention rules, and a revocation path. Do not scrape or resell
account data.

## 8. Security and credential handling

- Tokens are **bearer credentials**; assume they can write. Spendly must never
  call refunds, payouts, payment creation or preferences.
- Encrypt `encrypted_config` with envelope encryption (AES-256-GCM/libsodium),
  master key outside MySQL. Never log tokens, OAuth codes or raw reports.
- Use OAuth `state` (+ PKCE if supported), validate redirect URIs, bind tokens to
  `owner_id`, refresh before 180 days, persist rotated tokens atomically, and
  mark `reauth_required` on `invalid_grant`.
- Drop card columns at parse time; do not store payer IDs from `METADATA`.
- Verify webhooks: payment HMAC-SHA256 over
  `id:{data.id};request-id:{x-request-id};ts:{ts};`; report-ready uses
  **BCrypt**. Return 200 fast and deduplicate by notification ID.
- A fixed egress IP is **not required** (no documented allowlist) but is useful
  for monitoring; it is not a substitute for token security.

### Rust client

There is no official Rust SDK. The unofficial `mercadopago-sdk-rust` 0.1.1
(2022, `reqwest` 0.11) targets Checkout Pro and is unsuitable for OAuth/reports.
Use `reqwest` + `serde`/`serde_json`; `oauth2` for the code/refresh flow (or a
small manual `/oauth/token` client); `csv` for report parsing (configurable
delimiter/BOM); `chrono`/`time`; `rust_decimal`; `sha2`; `secrecy`/`zeroize`;
and `aes-gcm` for config encryption. There is **no request signing** for these
APIs — just `Authorization: Bearer`. Retry only 429/5xx with backoff, stream
report downloads to a temp file with size/time limits, and poll tasks with
backoff. Store a raw-CSV hash before parsing so a re-download is idempotent.

## 9. Risks and open questions

1. **Personal-account coverage (highest risk).** The docs are seller-oriented.
   MP’s blog says the all-transactions report includes payments made/received,
   transfers and charges, but a pure PF/no-commerce account generating it via API
   is unverified. Spike first.
2. **Card purchases and yields.** Purchases that do not debit the MP balance may
   only be in the card statement; “Informe de rendimientos” is a panel report.
   No public API was found for either. Keep CSV fallback.
3. **Transfer types and lookback.** Person-to-person transfers, bill payments and
   top-ups may use undocumented type/payment-method combinations; only the
   60-day window is documented, not total history. Collect real CSV samples.
4. **Limits and read-only scope.** Numeric rate limits are unpublished, and
   whether `read` alone blocks writes is unverified. Assume 429s and enforce
   read-only in Spendly’s client.
5. **Smaller unknowns.** No current balance API; GMT-4 vs IANA timezone conflict;
   report webhooks use BCrypt (not HMAC); test-account reports are empty; file
   retention/expiry is undocumented.

## 10. Recommended approach

1. **Start with CSV import** (m1.7). Accept “Todas las transacciones” and “Estado
   de cuenta” exports; the API returns the same CSV shape, so one parser serves
   both.
2. **Add OAuth + report sync.** Use the all-transactions report as the ledger;
   daily with a 7-day overlap, backfill in 60-day windows, trigger from the
   report-ready webhook with a cron fallback.
3. **Use `payments/search` only for enrichment**, not as the ledger; it misses
   transfers, withdrawals, yields and bill payments.
4. **Classify transfers conservatively.** Auto-map only
   `WITHDRAWAL`/`PAYOUT`/cancels; leave ambiguous bank transfers `pending` and
   pair with Bitso/bank sources by amount/date. Do not derive `investment_ops`
   from MP; yields are income.
5. **Spike on the user’s own account** before freezing the mapper: create the
   app, OAuth, generate a 60-day report, and inspect card purchases, SPEI, yields
   and bill payments. Ship only read-only paths; encrypt tokens and redact logs.

## Sources

All accessed **2026-12-05**.

- Mercado Pago Developers — Getting started (account requirement):
  https://www.mercadopago.com.mx/developers/es/docs/getting-started
- Mercado Pago Developers — Integrations panel:
  https://www.mercadopago.com.mx/developers/es/docs/your-integrations/introduction
- Mercado Pago Developers — Create application:
  https://www.mercadopago.com.mx/developers/es/docs/mp-point/create-application
- Mercado Pago Developers — Credentials:
  https://www.mercadopago.com.mx/developers/es/docs/credentials
- Mercado Pago Developers — OAuth: get access token:
  https://www.mercadopago.com.mx/developers/es/docs/security/oauth/creation
- Mercado Pago Developers — OAuth: renew access token:
  https://www.mercadopago.com.br/developers/en/docs/security/oauth/renewal
- Mercado Pago Developers — OAuth token reference:
  https://www.mercadopago.com.br/developers/en/reference/authentication/oauth/_oauth_token/post
- Mercado Pago Developers — Search payments reference (12 months, limit 50,
  offset 10,000, <365-day range):
  https://www.mercadopago.com.br/developers/en/reference/online-payments/checkout-pro/search-payments/get
- Mercado Pago Developers — Reports overview:
  https://www.mercadopago.com.mx/developers/es/docs/reports/introduction
- Mercado Pago Developers — All transactions report:
  https://www.mercadopago.com.mx/developers/es/docs/reports/account-money/introduction
- Mercado Pago Developers — All transactions report, API generation:
  https://www.mercadopago.com.mx/developers/es/docs/reports/account-money/api
- Mercado Pago Developers — All transactions report, generation/webhook
  signature:
  https://www.mercadopago.com.mx/developers/es/docs/reports/account-money/generate
- Mercado Pago Developers — All transactions report, fields/glossary:
  https://www.mercadopago.com.mx/developers/es/docs/reports/account-money/report-fields
- Mercado Pago Developers — Released money report:
  https://www.mercadopago.com.mx/developers/es/docs/reports/released-money/introduction
- Mercado Pago Developers — Released money API/columns:
  https://www.mercadopago.com.br/developers/en/docs/reports/released-money/api
- Mercado Pago Developers — Reports API reference (paths, task statuses,
  download):
  https://github.com/mercadopago/openapi/blob/main/spec3.yaml
- Mercado Pago Developers — Webhooks (topics, HMAC signature):
  https://www.mercadopago.com.mx/developers/en/docs/checkout-api-payments/additional-content/your-integrations/notifications/webhooks
- Mercado Pago Developers — Changelog, 429 `usage_quota_exceeded` (2026-07-15):
  https://www.mercadopago.com.co/developers/en/changelog?page=2
- Mercado Pago Developers — Test accounts:
  https://www.mercadopago.com.mx/developers/es/docs/checkout-api-orders/resources/test-accounts
- Mercado Pago Developers — Terms and conditions (Mexico, 2024-08-14):
  https://www.mercadopago.com.mx/developers/es/docs/resources/legal/terms-and-conditions
- Mercado Pago blog — Export and analyze your MP movements (report includes
  payments made/received, transfers and charges), 2026-08-28:
  https://www.mercadopago.com.mx/blog/exportar-analizar-movimientos-mercado-pago
- Mercado Pago blog — Check balances and movements (six-month in-app history;
  older periods on request), 2026-07-07:
  https://www.mercadopago.com.mx/blog/como-consultar-saldos-y-movimientos
- Mercado Libre learning — reports and yields in states-of-account:
  https://vendedores.mercadolibre.cl/aprender/nota/genera-reportes-y-mejora-tu-gestion-financiera-con-mercado-pago
- APIs.io — Mercado Pago rate-limit profile (third-party, unverified):
  https://apis.io/rate-limits/mercado-pago/mercado-pago-rate-limits
- crates.io — unofficial `mercadopago-sdk-rust` 0.1.1:
  https://docs.rs/mercadopago-sdk-rust/latest/mercadopago_sdk_rust
