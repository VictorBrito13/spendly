# Personal Finance App: Use Cases and Research Topics

> Working name: **Spendly**. Rust backend, PWA frontend.
> Basis: the Google Sheets workbook "Gastos" (11 tabs), read on 2026-12-01.
> Read-only access to external sources: the app never moves money.
> Note: tab names and column labels from the sheet are kept in Spanish because they are literal labels.

---

## 1. What your sheet already does (and what the app must replicate)

| Tab | What it contains | App module |
|---|---|---|
| **Data** | Daily entry: date, income (Ingreso), expense (Gasto), note (Nota), category (Necesario / Opcional; Insights also totals Extraordinario and Cultura). Weekly summary (Monday to Monday): total income, total expenses, balance, savings and investment, liquid balance. | Entry and transactions |
| **Investing** | Operations: date, asset, type (Compra / Venta / Transferencia), fiat amount, quantity, asset price in USD, custodian, fee in USD, notes. | Investments |
| **Filters-for-dashboard** | Quantity per asset, estimated net worth in USD and MXN, exchange rate, PNL, percentage return, liquidity vs volatile assets ratio, average purchase price of dollars. | Portfolio calculations |
| **Insights** | KPIs: total income, total saved, savings %, spending by category, money put into crypto, 12-month surplus rate, 6-month average monthly surplus. | Dashboard: insights |
| **Dash-Ahorro** | Per month: income, real spending, surplus, surplus rate, amount contributed to savings and investment, **reconciliation adjustment**, cumulative net worth. 6- and 12-month summaries. | Dashboard: savings |
| **Dash-Forecast** | Editable parameters (planned monthly savings, conservative haircut, annual change of crypto and gold, yield on pesos and stablecoins). Three scenarios (Plan, Historical, Conservative) and a 12-month projection. | Dashboard: forecast |
| **Dash-Portafolio** | Quantity and value per **custodian** (Revolut, Mercado Pago, Bitso (Nvio), Tangem, MEXC, Phantom), an "Unassigned" column, liquid money for expenses, distribution by asset type. | Dashboard: portfolio |
| **Dash-Comparativa** | Your figures against your age group and the Mexican average, with source and confidence level. | Dashboard: comparison |
| Filters for charts, Charts, Investing-Dashboard | Contents not read (Investing-Dashboard returned an empty range). Review them in the next pass. | To be defined |

### Observations that matter for the design

1. **"Ajuste de conciliación" (reconciliation adjustment)** and **"Sin asignar" (unassigned)** exist because manual entry drifts from real balances. With API sync these adjustments should shrink. The app needs an explicit reconciliation flow.
2. In **Investing**, several Phantom purchases have no asset price. The app should fill it in with an automatic historical price.
3. Amounts are stored as formatted text (`$ 1,000.00`) and dates as `m/d/yyyy`. The migration must parse both carefully.
4. Only **values** were read, not formulas. To replicate the exact business rules, the formulas must be extracted (see topic 9).
5. The sheet already separates **liquid money** from net worth (subscriptions reserve, available in account, cash) and reconciles it against column N of Data.

---

## 2. Use cases

**Actors:** **multi-user from day one**, with two roles — `user` (owns their own
money data) and `super_admin` (manages users/roles and the main catalogs). See
`docs/auth.md` for the permission matrix.
**Phases:** MVP = the minimum needed to stop using the sheet. V2 = automation. V3 = extras.

### 2.1 Entry and transactions

| ID | Use case | Description | Phase |
|---|---|---|---|
| UC-01 | Quickly record an expense or income | A four-field form (amount, date, note, category), usable one-handed and offline. Syncs when the network returns. | MVP |
| UC-02 | Categorize | Categories: Necesario (Necessary), Opcional (Optional), Extraordinario (Extraordinary), Cultura (Culture); editable. Suggest a category from previous notes ("Comida" → Necesario). | MVP |
| UC-03 | Edit, delete and search transactions | Filters by date, category, text and source. | MVP |
| UC-04 | Import your existing history | Load the Data and Investing tabs from Google Sheets or CSV, with a preview and duplicate detection. | MVP |
| UC-05 | Import source CSVs | Upload the Mercado Pago report or the Bitso export when no API is available. | MVP |
| UC-06 | Capture from a screenshot | Upload a screenshot (today you send it to Claude) and extract amount, date and merchant. The user confirms before saving. | V3 |
| UC-07 | Recurring expenses and subscriptions | Register periodic charges, warn before they hit, and set them aside from liquid money. | V2 |

### 2.2 Integrations (read-only)

| ID | Use case | Description | Phase |
|---|---|---|---|
| UC-10 | Connect Mercado Pago | Store credentials encrypted, sync transactions and show the status of the last sync. | V2 |
| UC-11 | Connect Bitso | Store the API key (without withdrawal permission), fetch ledger, trades, deposits and withdrawals. | V2 |
| UC-12 | Register on-chain wallets | Paste public addresses (Tangem, Phantom) per network, then read balances and transactions. | V2 |
| UC-13 | Sync now / scheduled sync | A manual button and a periodic job. Every run is logged (what it brought, what failed). | V2 |
| UC-14 | Classify imported transactions | New transactions arrive as "pending category" and are approved in bulk. | V2 |
| UC-15 | Detect duplicates and internal transfers | A Bitso withdrawal and the matching Mercado Pago deposit are one transfer, not an expense and an income. | V2 |

### 2.3 Investments and portfolio

| ID | Use case | Description | Phase |
|---|---|---|---|
| UC-20 | Record an investment operation | Buy, sell or transfer with asset, quantity, price, custodian and fee. | MVP |
| UC-21 | View portfolio by asset and by custodian | Quantity, value in MXN and USD, share of each asset. Includes "unassigned". | MVP |
| UC-22 | Calculate PNL and return | Weighted average cost, unrealized and realized gain or loss, percentage return. | MVP |
| UC-23 | Average purchase price of dollars | Equivalent to the current cell in your sheet. | V2 |
| UC-24 | Liquidity vs volatile assets ratio | Stablecoins + MXN against crypto + gold. | MVP |
| UC-25 | Reconcile balances | Compare the calculated balance with each custodian's real balance and create an explicit adjustment. | V2 |

### 2.4 Dashboard and insights

| ID | Use case | Description | Phase |
|---|---|---|---|
| UC-30 | Monthly savings summary | Income, real spending, surplus, surplus rate, amount contributed to savings, cumulative net worth. | MVP |
| UC-31 | Insights | The KPIs from Insights: savings %, spending by category, 6- and 12-month surplus rate, months with a positive surplus. | MVP |
| UC-32 | Savings projection | Three scenarios (Plan, Historical, Conservative) with editable parameters, at 6 and 12 months. Key question: "if I save X per month, how much will I have in Y months?" | MVP |
| UC-33 | Net worth projection with market assumptions | Annual return of crypto, gold, pesos and stablecoins as parameters. | V2 |
| UC-34 | Emergency fund | Months of spending covered by liquid savings. | V2 |
| UC-35 | Comparison with reference figures | Your figures against your age group and the Mexican average, with source and confidence. | V3 |
| UC-36 | Budgets and alerts | A limit per category and a warning as you approach it. | V3 |
| UC-37 | Savings goals | A goal with an amount and date, and progress toward it. | V3 |
| UC-47 | Planning companion | Chat with an in-app companion that clarifies planning doubts (inflation, deadlines, how much to set aside) and drafts savings goals or contributions for the user to confirm. It is a companion, not an advisor: it never predicts prices or recommends specific investments. | V3 |

### 2.5 Cross-cutting

| ID | Use case | Description | Phase |
|---|---|---|---|
| UC-40 | Secure access | Sign-in with email + password (Argon2id); short-lived JWT access token + rotating refresh token; automatic lock. | MVP |
| UC-41 | Secret management | Add, rotate and delete API keys. They are never shown again after saving. | V2 |
| UC-42 | Export and back up | Export everything to CSV or Google Sheets, plus an encrypted backup. | V2 |
| UC-43 | Install as a PWA and notifications | Installable on the phone, with a reminder to log expenses. | V2 |
| UC-44 | Multi-currency | MXN as the base currency; USD and assets with the exchange rate of each operation's day. | MVP |
| UC-45 | SuperAdmin catalog CRUD | Create, read, update and delete the main catalogs: categories, custodians, assets and forecast parameters. | MVP |
| UC-46 | Manage users and roles | SuperAdmin lists users, assigns the `user`/`super_admin` role, and deactivates accounts. | MVP |

### 2.6 Acceptance criteria for the critical use cases

- **UC-01:** an expense recorded offline appears on the server after reconnecting, without being duplicated.
- **UC-04:** after importing your sheet, the app's monthly totals match Dash-Ahorro (difference of $0.00).
- **UC-22:** an asset's PNL matches your sheet's current calculation within a defined tolerance.
- **UC-10 to UC-12:** repeating a sync does not create duplicate transactions (a unique external ID per source is used).
- **UC-41:** no key appears in logs, API responses or the frontend.

---

## 3. Suggested data model (draft)

Amounts are stored as exact decimals (`rust_decimal` in Rust, `DECIMAL(24,8)` in
MySQL). Never as `f64`. MySQL 8.4; UUIDs are `BINARY(16)` (`uuid::Uuid`)
generated in the app.

```text
users             id, email (unique), password_hash, role (user | super_admin), active, created_at
refresh_tokens    id, user_id, token_hash, expires_at, revoked_at, replaced_by
custodians        id, name (Revolut, Mercado Pago, Bitso, Tangem, MEXC, Phantom), type (bank | exchange | wallet | cash), active   -- global catalog
assets            id, symbol (MXN, USD, BTC, ETH, USDC, ...), type (fiat | stablecoin | crypto | gold), decimals               -- global catalog
categories        id, name (Necesario, Opcional, Extraordinario, Cultura), counts_as_real_spending                          -- global catalog
transactions      id, owner_id, date, type (income | expense | transfer), amount, currency, category_id,
                  note, custodian_id, source (manual | mercadopago | bitso | onchain | import),
                  external_id (UNIQUE together with source and owner_id), status (pending | confirmed), created_at
investment_ops    id, owner_id, date, asset_id, type (buy | sell | transfer), quantity, fiat_amount,
                  price_usd, fee_usd, custodian_id, note, external_id, source
balance_snapshots id, owner_id, date, custodian_id, asset_id, quantity, source (api | manual)
price_snapshots   id, date, asset_id, price_usd, price_mxn, provider
adjustments       id, owner_id, month, amount, reason  -- replaces "Ajuste de conciliación"
sync_sources      id, owner_id, type, encrypted_config, last_sync, status
sync_runs         id, source_id, started_at, finished_at, new_items, errors, details
forecast_params   id, owner_id, planned_monthly_savings, conservative_haircut, annual_change_volatiles, annual_yield_stables
```

Every user-owned row carries `owner_id` and is always queried scoped to the
authenticated user. `super_admin` manages users/roles and shared catalogs, not
other users' financial rows.

---

## 4. Proposed build order

1. **MVP:** UC-01 to 05, 20 to 22, 24, 30 to 32, 40, 44. Replaces the sheet for entry and dashboards.
2. **V2:** integrations (UC-10 to 15), reconciliation, automatic prices, PWA with full offline support.
3. **V3:** screenshot capture, budgets, goals and comparison.

Before the MVP it is worth doing research spikes 1 to 3 (section 5), so the model is not designed against an API that does not deliver what we expect.

---

## 5. Research topics

Each topic lists what we already know, the open questions and the expected deliverable.

### Topic 1. Mercado Pago (account transactions)

**What we know**
- `GET /v1/payments/search` exists with a Bearer token. It returns payments made and received, and the documentation says it covers the **last 12 months**. ([reference](https://www.mercadopago.com.br/developers/en/reference/online-payments/subscriptions/search-payments/get))
- There is a **reports API** (Released money and All transactions) that can be generated manually or scheduled. This route appears more complete for account movements. ([Released money docs](https://www.mercadopago.com.mx/developers/es/docs/checkout-pro/additional-content/reports/released-money/api))
- All documentation is aimed at sellers and integrators, not personal accounts.

**Open questions**
- Can a personal account create an "application" in the developer panel and obtain its own access token?
- Which movements actually show up? Mercado Pago card purchases, SPEI transfers, yields, bill payments, reserved funds.
- Can the report be downloaded through the API (status, polling, download URL), and in what format (CSV)? Which columns does it include?
- How much history does the report return? Are there useful webhooks for a personal account?
- Does the token expire? Is OAuth needed or is the production token enough?
- How are internal transfers identified so they are not counted as spending?

**Deliverable:** a one-page note with the recommended flow (direct API, scheduled report or manual CSV), the column mapping to `transactions`, and a test script in Rust.

### Topic 2. Bitso (and the "Nvio" case)

**What we know**
- REST API with HMAC-SHA256 signing (`Authorization: Bitso <key>:<nonce>:<signature>`). Documentation at [docs.bitso.com](https://docs.bitso.com/).
- Relevant endpoints: ledger, user trades, deposits and withdrawals. A community crate exists ([bitsors](https://docs.rs/bitsors/latest/bitsors/client/struct.Bitso.html)), though writing your own client with `reqwest` and `hmac` is straightforward.
- Key permissions: Place orders, View balances, View account information, Perform security actions and Make withdrawals. **There is no pure read-only permission**: retrieving trades and open orders falls under "Place orders". ([credentials doc](https://docs.bitso.com/bitso-api/docs/2-generate-your-api-credentials))
- The key can be **restricted by IP** (up to 5 addresses).

**Open questions**
- Does the ledger respond with only "View balances" and "View account information", or does it require "Place orders"? Test with a throwaway key before deciding.
- If "Place orders" is needed: is the risk acceptable with the IP allowlist on and "Make withdrawals" **disabled**?
- Your sheet says "Bitso (Nvio)": does the Nvio account use the same Bitso API, or is it a separate product with different authentication?
- If restricting by IP, the backend needs a **fixed outbound IP** (hosting with a static IP, or a proxy). Pick hosting with this in mind.
- Pagination (marker), rate limits and a test environment (sandbox).
- Mapping the ledger to `transactions` and `investment_ops` (buy, sell, fee, deposit, withdrawal).

**Deliverable:** a permission → endpoint matrix, a decision on the key, and a minimal Rust client that fetches ledger and balances.

### Topic 3. Reading the blockchain (Tangem, Phantom and other addresses)

**What we know**
- Tangem is a hardware wallet: **there is no API with your history**. You read the **public addresses** on each network, as CoinLedger or Waltio do. ([CoinLedger guide](https://help.coinledger.io/en/articles/10546911-tangem-wallet-blockchain-import-guide))
- The app never touches private keys or seed phrases, only public data.
- For EVM networks, [Etherscan API V2](https://docs.etherscan.io/etherscan-v2) unifies 50+ chains under one key. The free plan allows up to 100,000 calls per day, with mandatory attribution. ([pricing](https://etherscan.io/api/pricing))
- Etherscan has reduced free access on some chains (Base and Optimism, according to Blockscout), which offers compatible endpoints. ([migration guide](https://docs.blockscout.com/devs/migrate-from-etherscan))
- On UTXO networks, Tangem can **rotate addresses**; the balance is the sum across all of them. Tracking a single address can give an incomplete balance. ([Tangem](https://tangem.com/uk/blog/post/dynamic-address-utxo/))

**Assets in your sheet:** BTC, ETH, USDC, USDT, TRX, XLM, LINK, PAXG, XAUT. Each network needs its own provider.

**Open questions**
- Which network each asset lives on and in which wallet (Tangem vs Phantom). Phantom supports several networks, so confirm which ones.
- Provider per network: EVM (Etherscan V2 or Blockscout), Bitcoin (an explorer API with address lookup, or xpub), Tron, Stellar, Solana.
- Is an aggregator (CoinStats, Tatum) worth it to avoid integrating each network? Costs, limits and what account data they see.
- How to read token transfers (ERC-20), internal transactions and gas fees.
- How to tell a movement between your own wallets (a transfer) from a purchase or payment.
- For BTC with dynamic addresses: can the xpub be obtained from Tangem, and is it safe to store?

**Deliverable:** an asset → network → provider → endpoint table, and a balance reader by address for at least EVM and one non-EVM network.

### Topic 4. Prices and exchange rate

- Source of current and historical prices for BTC, ETH, stablecoins, PAXG and XAUT (CoinGecko, for example). Free-plan limits.
- USD/MXN exchange rate: official source (Banxico) vs a commercial provider. **To verify**: access method and token.
- Which price to use when valuing a past purchase (day's price, closing price, or price paid).
- Cache and refresh frequency to stay under limits.

**Deliverable:** chosen provider, caching strategy, and a `price_snapshots` table that fills itself.

### Topic 5. Capture from screenshots (OCR or vision model)

- Today you send screenshots to Claude. Evaluate an in-app flow: upload an image, extract amount, date and merchant, and ask for confirmation.
- Compare a vision model via API against local OCR. Cost per image, accuracy on banking apps, and privacy (screenshots contain sensitive data).
- What is kept from the image (ideally nothing after extraction).

**Deliverable:** a test with 20 real screenshots and the accuracy rate per field.

### Topic 6. Rust backend architecture

- Web framework (Axum), data access (SQLx), database (**MySQL 8.4**, multi-user), migrations.
- Scheduled jobs for syncing (tokio-cron-scheduler, apalis or similar) with retries and logging to `sync_runs`.
- Money handling with `rust_decimal` and rounding rules.
- Encryption of secrets at rest (for example `age`, libsodium, or envelope encryption with a master key kept outside the database).
- Authentication with **JWT** (short-lived access token + rotating refresh token) and a password credential (Argon2id). See `docs/auth.md`.
- Hosting: single AWS EC2 behind nginx (see `docs/provision.md`); fixed outbound IP (see topic 2).

**Deliverable:** a repo skeleton with a health route, initial migrations and an example job.

### Topic 7. PWA frontend

- Framework decision: **Next.js (App Router, TypeScript)** is chosen; vanilla JS/HTML is the long-term migration target. Components follow Atomic Design (see `docs/development-standard.md`).
- Offline-first: IndexedDB, a queue of pending operations and conflict resolution when syncing.
- Service worker and caching strategy (Workbox or Serwist).
- Push notifications in a PWA, especially on iOS (installation requirements). **To verify**.
- Charting library for the dashboards (Recharts, ECharts or another) and a mobile-first design.

**Deliverable:** a minimal installable PWA that records an expense offline and syncs it.

### Topic 8. Security and privacy

- Threat model: what happens if the database, an API key or the server leaks.
- Rules: read-only keys whenever possible, IP restriction, periodic rotation, no secrets in logs.
- Encrypted backups and a retention policy.
- What data goes to third parties (prices, OCR, on-chain providers) and what must never leave.

**Deliverable:** a one- to two-page document with the threat model and the list of controls.

### Topic 9. Business rules and formulas from your sheet

- Extract the **formulas** (not only values) from Data, Investing, Filters-for-dashboard and the dashboards.
- Define precisely: real spending (what it excludes), surplus, surplus rate, cumulative net worth, reconciliation adjustment, average cost, PNL and each forecast scenario.
- Edge cases: asset sales (they do not count as income), incomplete weeks, months without data.

**Deliverable:** a specification of each indicator with a formula and a numeric example that works as an automated test against your sheet.

### Topic 10. Migration from Google Sheets

- Reading with the Sheets API (or exporting CSV), parsing `$ 1,000.00` and `m/d/yyyy`.
- Deduplication rules, and what to do with summary rows mixed in with data (in Data, columns H to N are summaries, not transactions).
- Validation: monthly totals equal to Dash-Ahorro.
- Coexistence strategy: keep the sheet running in parallel for a while?

**Deliverable:** an idempotent import script with a differences report.

### Topic 11. Terms of use and API limits

- Terms of use of Mercado Pago, Bitso, Etherscan and price providers for automated personal use.
- Rate limits, daily quotas and attribution requirements.

---

## 6. Suggested research order (time-boxed)

| Order | Topic | Suggested time | Why first |
|---|---|---|---|
| 1 | 9. Sheet formulas | 0.5 day | Defines the core of the MVP |
| 2 | 1. Mercado Pago | 1 day | Highest uncertainty (personal account) |
| 3 | 2. Bitso | 1 day | Decides key permissions and the fixed IP |
| 4 | 3. Blockchain | 1 to 2 days | Many networks, so scope it down |
| 5 | 6 and 7. Rust and PWA | 1 day | Project skeleton |
| 6 | 4. Prices | 0.5 day | Needed to value the portfolio |
| 7 | 10. Migration | 0.5 day | Closes the MVP |
| 8 | 5, 8 and 11 | as progress allows | Can run in parallel |

---

## 7. Resolved decisions & remaining questions

Resolved:
1. **Multi-user from day one** with roles `user` and `super_admin` (`docs/auth.md`).
2. **Hosting:** a single AWS EC2 behind nginx, Docker Compose, Jenkins
   (`docs/provision.md`).
3. **Database:** MySQL 8.4.
4. **Frontend:** Next.js (App Router, TypeScript), PWA, vanilla-JS migration path.
5. **Auth:** JWT access + refresh tokens, password credential (Argon2id).
6. **Auth deferrals:** no password reset, no MFA and no email verification for now
   — all three are future additions (`docs/auth.md` §11).

Remaining:
1. Do MEXC, Revolut and Phantom go into the app? Your sheet uses them as custodians but you did not list them as sources to connect. MEXC and Phantom could be covered with CSV or on-chain reads.
2. How important is full offline mode from the MVP?