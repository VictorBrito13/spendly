# Revolut and Other Sources — Read-only Sync Research

Status: **research complete** (2026-12-05)
Scope: Revolut Mexico, MEXC, Nvio, Mexican banks/aggregators, and the canonical CSV fallback. Sibling files cover Mercado Pago, Bitso and on-chain.
Constraint: read-only only; Spendly never moves money or stores withdrawal-capable credentials.

## Verdict

No official, self-serve read API is documented for a Mexican Revolut personal account in 2026. Revolut Mexico is a real bank for personal customers, but its public API is Business-only and its Open Banking API is a UK/EEA regulated-TPP product; Revolut is CSV/Excel-only for V2. MEXC is the one remaining direct API worth building: read-only keys, IP restriction and rotation are possible, but history is short and futures are partial, so recent API sync plus CSV backfill is right. Nvio is a Bitso-group MXN wallet with no public personal read API; treat it as a statement source. Mexican bank aggregation is not viable in V2: transactional open finance is unregulated, Plaid/Finicity exclude Mexico, Belvo lists no Mexican bank-transaction product, and Syncfy/Finerio are sales-gated B2B. The canonical CSV import is the primary integration surface, not a last resort.

## Source capability matrix

| Source | Official read API | Official export | Recommended V2 path |
| --- | --- | --- | --- |
| Revolut MX | No | PDF/CSV per currency | CSV adapter |
| MEXC | Spot/futures API | Web export | API recent + CSV backfill |
| Nvio | No personal API | Statements | CSV or Bitso ledger |
| Mexican banks | No general API | CSV/PDF | Per-bank CSV |
| Aggregators | B2B only | — | Optional BYO key |
| On-chain | Public chain data | — | Sibling research |

## 1. Revolut in Mexico (2026)

| Question | Finding |
| --- | --- |
| Available to Mexican residents? | **Yes.** Full banking launched 27 Jan 2026; the app is open to residents with INE and a Mexican address [S1][S2]. |
| Personal accounts? | **Yes.** Personal, joint and family accounts, savings yield, cards, bill pay, direct debits and ~30 currencies [S1]. |
| Business accounts? | **No.** Revolut Business's supported-country list excludes Mexico [S3]; the local CEO said in Feb 2026 that business services would launch "next year", i.e. 2027 [S4]. |
| Regulated? | **Yes.** Revolut Bank, S.A., Institución de Banca Múltiple, is CNBV-licensed [S1]. |

Mexico is a real market, not a waitlist; the usual API answer is UK/EEA-specific.

## 2. Revolut APIs, auth and consent

| Route | Who can use it | Auth / consent | Available for Mexico? |
| --- | --- | --- | --- |
| Personal API | **None** | — | No |
| Business API | Revolut Business customers, Grow plan and above | API key as `Bearer`; optional Ed25519 signing; per-key permissions | No, because Business is not offered in Mexico [S3][S5][S6] |
| Open Banking API | Regulated TPPs and Revolut partners | mTLS transport certificate (OBIE/eIDAS) + OAuth2 token + account-access consent | Not documented; docs describe UK/EEA Open Banking [S7][S8] |
| App statement export | Account holder | App login + registered device | **Yes** [S9] |

Revolut's FAQ states: "There's no public API for personal Revolut accounts" [S5]. The Business API exposes accounts, transactions, counterparties, payments, FX and webhooks, with read-only key scopes, but requires a Business account, which Mexico lacks [S3][S6]; a personal user cannot use it.

Open Banking is a regulated pipe: it requires a transport certificate and private key; production needs an OBIE or eIDAS certificate from a regulated CA [S7]. Read permissions include `ReadAccountsBasic`, `ReadAccountsDetail`, `ReadBalances`, `ReadTransactionsBasic`, `ReadTransactionsCredits`, `ReadTransactionsDebits` and `ReadTransactionsDetail` [S8]. Under PSD2, full history is available only five minutes after consent; afterwards the API returns the last 90 days and should be polled no more than four times per account per 24 hours [S7]. No Mexican entity or consent flow is documented.

The Mexican personal contract makes the app the only electronic-banking channel and requires a registered device and authentication, with no simultaneous sessions [S10]; no API or automated-access right is granted. No Mexico-specific anti-scraping clause was found, but the channel restriction plus the absence of an API rules out unattended scraping. **Inference:** scraping is outside the intended access model and is excluded. PSD2 does not apply in Mexico, and transactional open-finance rules are unpublished (see §6), so there is no regulated consent API to fall back on.

## 3. Revolut without an API: export and mapping

Revolut Mexico generates statements per currency: Home → Accounts → currency → More → Statement → period → PDF or Excel → Generate [S9]. One file covers one currency; Pockets are included; the period is user-selected, with no published maximum beyond account opening [S9][S11].

The "Excel" export is a CSV in practice. Independent importers document the header as `Type,Product,Started Date,Completed Date,Description,Amount,Fee,Currency,State,Balance`. This list is **observed, not published**; verify it with a real Mexican export [S11]. `State` can be `COMPLETED`, `PENDING`, `REVERTED`, `DECLINED` or `FAILED`; `Amount` is signed; `Fee` is separate; exchanges produce two rows, one per currency [S11].

| Revolut row | Spendly treatment |
| --- | --- |
| Card payment / completed debit | `transactions` expense; custodian `Revolut`; note from `Description`; row currency |
| Top-up / transfer in | `transactions` income or transfer, depending on counterparty; internal Revolut moves are transfers |
| `EXCHANGE` pair | `transactions` transfer between own currency pockets; link the legs; count neither as income nor expense |
| `Fee` / interest / cashback | Fee: expense or fold into parent; interest/cashback: income; never drop the fee |
| `Balance` | `balance_snapshots` for reconciliation |
| `PENDING`, `REVERTED`, `DECLINED`, `FAILED` | Skip; re-export completed rows later |

There is no transaction ID. Use a deterministic `external_id` over the immutable row semantics (source, timestamps, description, amount, fee, currency, balance) plus an occurrence counter, per m1.7 [S11]; never the row number, so overlapping exports dedupe. PDF is official but fragile; keep it manual. Email parsing is unsupported.

## 4. MEXC

MEXC is the one remaining source where a direct API is justified. There is **no read-only preset**: the user ticks the view-only block in each section and leaves trade/withdraw/transfer disabled [S12].

| Data | Endpoint | Permission | Practical limit |
| --- | --- | --- | --- |
| Spot balances | `GET /api/v3/account` | `SPOT_ACCOUNT_READ` | Weight 10; 2 req/s [S12] |
| Spot fills | `GET /api/v3/myTrades` | `SPOT_ACCOUNT_READ` | Last month only; max 1000; weight 10 [S13] |
| Spot orders | `GET /api/v3/allOrders` | `SPOT_DEAL_READ` | Last 7 days; max 1000; weight 10 [S14] |
| Deposits | `GET /api/v3/capital/deposit/hisrec` | `SPOT_WITHDRAW_READ` | 7-day default window; max 90 days; max 1000; weight 10 [S15] |
| Withdrawals | `GET /api/v3/capital/withdraw/history` | `SPOT_WITHDRAW_READ` | 7-day default window; max 90 days; max 1000; weight 1 [S16] |
| Futures balances/positions/orders/funding | `/api/v1/private/...` | `CONTRACT_*_READ` | Separate API; coverage partial; verify |
| CSV export | MEXC web | — | 540 days (current docs) / 3 years (older); columns not documented [S13] |

Auth uses HMAC SHA256 with `X-MEXC-APIKEY`, `timestamp` and `signature`. Keys support up to 10 IPs; no-IP keys expire after 90 days [S12]. Disable spot trade, futures order placing, withdrawal and transfer. Deposit and withdrawal **history** both use `SPOT_WITHDRAW_READ`; despite the name it is read-only and does not enable withdrawals [S15][S16].

Rate limits: 300 weight/10s per IP, 500/10s per UID; 429 includes `Retry-After`; repeated violations ban IPs 2 min–3 days [S12]. A full `myTrades` sweep is expensive: weight 10 per symbol means ~30 symbols exhaust the IP budget. Sync held/traded symbols only, or use CSV.

Pagination is time-window/orderId based. History is weak: spot fills one month, orders seven days, deposits/withdrawals 90 days in seven-day windows [S13][S14][S15][S16]. Current docs say web export covers 540 days [S13]; older docs say three years. Treat the horizon as **unverified** and let CSV backfill define it. Futures coverage must be verified; the spot API is the reliable surface, so futures history is CSV-first.

| MEXC record | Spendly treatment |
| --- | --- |
| Spot buy/sell | `investment_ops` buy or sell: asset = base; quantity = `qty`; fiat_amount = `quoteQty`; price_usd = `price` if quote is a USD stablecoin, else convert; fee_usd = `commission` converted; custodian `MEXC`; external_id = trade `id` |
| Deposit / withdrawal | `transactions` transfer in/out; link to the on-chain wallet transfer (UC-15); external_id = `txId` / withdrawal `id` or `transHash` |
| Futures realized PnL / funding | `investment_ops` adjustment, or defer to balance snapshots; do not mix into spot cost basis |
| Balances | `balance_snapshots` |

Sync: one CSV backfill (spot + futures), then API every 6–24 hours for balances, recent fills and last seven days of deposits/withdrawals. Overlap windows; dedupe on `id`/`txId`/`transHash`. Surface key expiry and permission errors (`401`, `403`, `700007`) in `sync_runs`; never call a write endpoint.

## 5. Nvio

Nvio Pagos México, S.A.P.I. de C.V. is an IFPE regulated by CNBV and Banxico under the Ley Fintech [S17][S18]. It is the Bitso-group entity that operates the MXN e-money wallet and SPEI deposits/withdrawals, with downloadable statements and no deposit insurance [S17][S18][S19].

Its business side uses Bitso Payouts/Funding APIs for SPEI transfers and webhooks [S19]—payment initiation, not personal read history. No public personal Nvio read API or CSV spec was found. The sibling Bitso research recommends treating Nvio as **part of the Bitso custodian**, not a second one: Bitso's ledger sees Nvio MXN movements as ordinary fundings/withdrawals. Use the ledger when linked; for Nvio-only accounts, use statement CSV/manual. Do not build a separate client.

## 6. Mexican banks and open-banking aggregators

| Provider | Mexican bank data | Auth / consent | Pricing / access | Verdict |
| --- | --- | --- | --- | --- |
| Plaid | No; country codes exclude Mexico [S24]. | OAuth/credentials | Custom | Out |
| Finicity | No; US/Canada only [S25]. | Partner token | Enterprise | Out |
| Belvo | Not documented for MX bank data; MX docs list SAT, IMSS/ISSSTE, direct debit only [S20]; marketing claim is contested [S30]. | Link + consent | US$1,000/mo; sandbox free; production gated [S21] | Out; BYO key later |
| Syncfy | Yes: 83 banks, 4 wallets incl. BBVA, Santander, Banorte, HSBC, Bitso, Mercado Pago; read-only JSON [S22][S23]. | B2B consent; ISO 27001 [S23] | Quote | Best coverage, sales-gated |
| Finerio | Historically 12 largest MX banks, white-label [S29]; re-verify. | B2B | Quote | Alternative |
| Mesh | No bank data; crypto on/off-ramps only [S26]. | — | Per tx | Out |
| Nu/Klar/Revolut MX | Not confirmed in lists checked. | — | — | Gap |

Ley Fintech Art. 76 requires standardized APIs for open, aggregated and transactional data. Only open-data rules (CNBV, 2020) and aggregated data for bureaus/clearinghouses (Banxico Circular 2/2020) are in force. Transactional rules were unpublished as of 14 Nov 2026; an amparo over the delay was filed in Jan 2026, with no CNBV timeline [S27][S28]. Aggregators therefore use private connections and sometimes scraping, not a regulated consent API [S27]—a dependency a personal app should avoid.

**Inference:** an aggregator route hands credentials or a consent token to a third party, with LFPDPPP consent, minimization, revocation and financial-secrecy duties; regulated entities also face CNBV data-residency rules [S23]. For Spendly that means a processor contract, onboarding and per-call cost—none fits a single-user, self-hosted V2. A later BYO-key adapter is the only sensible shape; never bundle credentials.

## 7. Canonical CSV fallback (contract)

The canonical CSV is the stable boundary for sources without an API and for API backfills. It extends m1.7's header mapper, preview and duplicate rules.

```text
transactions: external_id,date,type,amount,currency,custodian,note,category,status
investments:  external_id,date,op_type,asset,quantity,fiat_amount,fiat_currency,price_usd,fee_usd,custodian,custodian_to,note
```

- `external_id`: source ID when stable (MEXC trade ID or hash, withdrawal ID, Revolut row hash); otherwise m1.7's `import:v1:sha256(...)` plus an occurrence counter. Never the row number.
- `date`: ISO `YYYY-MM-DD` preferred; accept `dd/MM/yyyy` for source CSVs and `m/d/yyyy` for sheet exports, as m1.7 does.
- Amounts: decimal point, no separators or symbols; positive amounts with `type`/`op_type` carrying direction. ISO 4217 currency; MXN is the base and FX is applied per operation date.
- Enums: `type` = income | expense | transfer; `status` = pending | confirmed; `op_type` = buy | sell | transfer | bonus | yield | adjustment | conversion.
- Catalogs: names resolve case-insensitively; unknown values are row errors, never silent creates.
- Format: UTF-8 (BOM ok), comma/semicolon/tab, header within 10 rows, max 5 MiB / 20k rows / 64 columns, no formulas.
- Dedup: `UNIQUE(owner_id, source='import', external_id)`; overlapping exports are safe and soft-deleted rows stay duplicates.

Source notes: Revolut needs one file per currency, `State` filtering and exchange pairs; MEXC uses CSV for history/futures and the API for recent activity; bank Spanish headers are handled by the alias mapper. A hand-built CSV beats a brittle PDF parser.

## 8. Recommendation matrix and order of work

| Source | V2 path | Priority | Effort | Risk | Notes |
| --- | --- | --- | --- | --- | --- |
| Generic CSV | Contract + adapters | P0 | M | Low | Enabler |
| Revolut | CSV/Excel adapter | P1 | S | Low–Med | No API; per-currency; states/fees/exchanges |
| MEXC | Read-only API + CSV backfill | P1 | M | Med | 90-day key; short history; partial futures |
| Nvio | CSV or Bitso ledger | P2 | S | Low | No personal API |
| Mexican banks | Per-bank CSV | P2 | S | Low | Aggregator later |
| Aggregator | Optional BYO key | P3 | L | High | Cost/legal/coverage |

Order: (1) lock the CSV contract and aliases in m1.7; (2) Revolut import with exchange/fee handling and reconciliation; (3) MEXC read-only keys, recent API sync and CSV backfill; (4) Nvio import linked to Bitso; (5) revisit aggregators in 2027 as BYO-key only; (6) no scraping, email parsing or PDF-first pipelines.

## 9. Open questions

1. What is the exact Revolut Mexico CSV header, is it labelled "Excel", what maximum period applies, and how are Pockets, interest, fees and cashback represented?
2. Will Revolut Mexico launch business accounts and an API/partner program in 2027, and would it include read-only account data?
3. What is MEXC's true history horizon: one month (API), 540 days (current docs), or three years (older docs)? What exactly does the web CSV contain, and which permission toggles cover deposit/withdrawal history?
4. Does Nvio offer any personal statement export beyond web/app, and do its MXN movements appear in the Bitso ledger?
5. Can Syncfy or Finerio provide a self-serve or low-volume tier for a single-user app, and do they cover Nu, Klar and Revolut Mexico?
6. Is Belvo still selling Mexican bank-transaction aggregation, given its public docs list only fiscal/employment and direct debit for Mexico?
7. When will Mexico publish transactional open-finance rules, and should Spendly support PDF statement parsing for Revolut as a fallback?

## Sources

All sources accessed 2026-12-05.

| ID | Source | URL |
| --- | --- | --- |
| S1 | Revolut MX launch | https://www.revolut.com/en-MX/news/revolut_launches_full_banking_operations_in_mexico_accelerating_global_expansion/ |
| S2 | Revolut MX site | https://www.revolut.com/es-MX/ |
| S3 | Business countries | https://help.revolut.com/en-US/business/help/setting-up-an-account/is-my-business-eligible/where-is-revolut-business-available/ |
| S4 | Cronista business | https://www.cronista.com/mexico/finanzas-economia/revolut-apuesta-al-nearshoring-y-al-plan-mexico-para-crecer-en-el-segmento-empresarial-dice-ceo-local/ |
| S5 | No personal API | https://www.revolut.com/business/business-api/ |
| S6 | Business API docs | https://developer.revolut.com/docs/api/business |
| S7 | Open Banking API | https://developer.revolut.com/docs/api/open-banking |
| S8 | Open Banking consent | https://developer.revolut.com/docs/open-banking/create-account-access-consents |
| S9 | Revolut MX statements | https://help.revolut.com/es-MX/help/profile-and-plan/managing-my-account/account-statement-per-chosen-currency/ |
| S10 | Revolut MX contract | https://cdn.revolut.com/terms_and_conditions/pdf/cuenta_revolut_ec7d400f_2.0.0_1764988871_es.pdf |
| S11 | Revolut CSV fields | https://github.com/lastunicorn/revolut-toolkit |
| S12 | MEXC Spot intro | https://www.mexc.com/api-docs/spot-v3/introduction |
| S13 | MEXC myTrades | https://www.mexc.com/api-docs/spot-v3/spot-account-trade/account-trade-list |
| S14 | MEXC allOrders | https://www.mexc.com/api-docs/spot-v3/spot-account-trade/all-orders |
| S15 | MEXC deposit history | https://www.mexc.com/api-docs/spot-v3/wallet-endpoints/deposit-historysupporting-network |
| S16 | MEXC withdraw history | https://www.mexc.com/api-docs/spot-v3/wallet-endpoints/withdraw-history-supporting-network |
| S17 | Nvio site | https://nvio.mx/ |
| S18 | Nvio terms | https://nvio.mx/legal/terms |
| S19 | Bitso Nvio docs | https://docs.bitso.com/bitso-payouts-funding/docs/nvio-clabe-bitso-transfer |
| S20 | Belvo institutions | https://developers.belvo.com/developer_resources/resources-available-institutions |
| S21 | Belvo pricing | https://belvo.com/plans-and-pricing/ |
| S22 | Syncfy coverage | https://syncfy.com/en/coverage/ |
| S23 | Syncfy Open Data | https://syncfy.com/products/opendata/ |
| S24 | Plaid institutions | https://plaid.com/docs/api/institutions/ |
| S25 | Finicity docs | https://developer.finicity.com/admin/docs |
| S26 | Mesh ramps | https://www.meshpay.com/on-off-ramps |
| S27 | OFI open banking MX | https://openfinance.institute/noticias/hay-open-banking-en-mexico |
| S28 | OFI Article 76 | https://openfinance.institute/noticias/articulo-76-ley-fintech-mexico-datos |
| S29 | Finerio API Lite | https://blog.finerioconnect.com/tenemos-un-nuevo-servicio-api-finerio-connect-lite/ |
| S30 | Belvo 7 years | https://belvo.com/blog/7-years-anniversary-belvo/ |
