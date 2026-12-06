# Spendly V2 provider sync — research overview and recommendations

Status: **research** (2026-12-05); synthesis of the five studies.
Basis: research files 01–05, `roadmap.md` Phase 2, and
`docs/use-cases-and-research.md` UC-10..UC-15 / Topics 1–3. No provider was
re-tested; source uncertainty flags remain.

## Purpose and scope

V2 must stop retyping what can be read while preserving the sheet's reconciliation
discipline. This overview converts the five studies into Phase-2 decisions.

**Scope:** read-only sync for UC-10..UC-15: Mercado Pago, Bitso/Nvio, on-chain
wallets, Revolut, MEXC, Mexican banks/aggregators, and CSV.
**Out:** money movement, trading, withdrawals, seeds/private keys, scraping,
email parsing, PDF-first pipelines, V3 capture.

## Executive summary

- **CSV first.** Extend m1.7 as the shared parser and dedup boundary; it is the
  primary surface, not a fallback.
- **Mercado Pago first, after a personal-account spike.** All-transactions report
  in ≤60-day windows; search enriches; Released money reconciles only.
- **Bitso with a constrained key.** Test read-only `/ledger/`; if Place orders is
  needed, disable withdrawals/security and allowlist an Elastic IP. Nvio is one
  Bitso custodian.
- **On-chain is per-network.** MVP EVM Ethereum + Bitcoin + Tron; Stellar next;
  Solana conditional; 6–8 weeks.
- **Revolut CSV-only; MEXC later.** No personal Revolut API; MEXC is the remaining
  direct API, with CSV backfill.
- **No bank aggregation in V2.** Per-bank CSV now; BYO-key later; never bundle
  credentials.
- **Substrate before adapters, then m2.5.** m2.11 + m2.4 foundation precedes live
  credentials; transfers stay suggestions with exact-reference auto-link.

## Source verdict matrix

| Source | Viable sync path | Read-only/auth | History depth | Effort/risk | V2 recommendation |
| --- | --- | --- | --- | --- | --- |
| **Mercado Pago** | OAuth → all-transactions CSV ≤60 days; search enrichment | OAuth bearer; 180-day token; read scope **unverified** | 60 days/request; lookback undocumented; search 12 months; backfill 24 months | Medium effort/risk; personal coverage top risk; card/yields low confidence | **Now** (m2.1); CSV first |
| **Bitso / Nvio** | HMAC; `/v3/ledger/` canonical; enrich trades/fundings/withdrawals; Nvio = MXN wallet | HMAC nonce v2, IP allowlist; true read-only **undocumented**; ledger **untested** | No date filters; 24-month default/all history; 15–30 min sync | Medium effort; permission test, 300 RPM | **Now** (m2.2) after test; Nvio CSV |
| **On-chain wallets** | Per-network indexers: Etherscan/Blockscout, Esplora + xpub, TronGrid, Horizon, Helius | Public addresses; encrypted xpub; no keys/signing | Full EVM/BTC/Tron; Stellar ~1 year | **High effort**; 6–8 weeks | **Now, scoped** (m2.3): EVM Ethereum + BTC + Tron |
| **Revolut** | Per-currency CSV; no personal API; Business absent in Mexico; Open Banking UK/EEA | User export | User-selected; no published max | Small effort; low–medium risk; observed header; no tx ID | **CSV-only** |
| **MEXC** | Read-only-key spot API + CSV; futures CSV-first | HMAC; no read-only preset; IP allowlist 10; no-IP key expires 90 days | Fills 1 month; deposits/withdrawals 90 days; CSV 540 days/3 years **unverified** | Medium effort/risk; short history | **Later** (P1) |
| **Mexican banks / aggregators** | Per-bank CSV; aggregators B2B (Syncfy; Finerio) | Bank export; aggregator consent | Statement-defined | CSV effort low; aggregator high | **CSV now**; BYO-key 2027 |
| **CSV fallback** | Canonical transactions/investments CSV; aliases, preview, dedup | Upload | Export-defined | Medium effort; low risk | **Now** (P0) |

## Recommended delivery order

Roadmap lists m2.4/m2.11 after m2.1–m2.3. Recommended sequencing treats their
dependencies as completion gates: build the substrate first so adapters do not
invent storage, retries and dedup. Update roadmap wording when planning.

### Spikes before planning

| Spike | Question | Exit criteria | Blocks |
| --- | --- | --- | --- |
| **Mercado Pago personal-account coverage** | Can a pure PF account activate production credentials and generate the full report? What do card, SPEI, yields and bills look like? | Real 60-day CSV + mapping; API vs CSV decision | m2.1 |
| **Bitso ledger permission** | Do `/ledger/`, fundings and withdrawals work with the read-only profile? | Success/`0202`; key profile; EIP confirmed | m2.2 |
| **Revolut Mexico API absence** | Research 04 concludes no personal API; confirm no partner route and validate a real export | No-API conclusion; header validated | CSV adapter |
| **On-chain provider choice** | Which assets/networks/wallets? Which provider per network? Is EVM + BTC + Tron enough? | Asset → network → provider table; Dynamic Addresses state; ToS | m2.3 |

### Module order

| Order | Module | Scope | Depends on | Rationale |
| --- | --- | --- | --- | --- |
| 1 | m1.7 follow-up | CSV contract, aliases, MP parser, Revolut CSV | m1.7 | P0; parsing before OAuth |
| 2 | **m2.11 + m2.4 foundation** | Secrets; sources, runs, items, cursors, lease, adapter port | Spikes; m1.7 | Shared substrate |
| 3 | **m2.1 Mercado Pago** | OAuth, report sync, enrichment, CSV fallback | Foundation; MP spike | First ledger; highest risk |
| 4 | **m2.2 Bitso** | HMAC, ledger, Elastic IP, key profile | Foundation; Bitso spike | Second ledger; enables matching |
| 5 | **m2.3 wallets** | EVM + BTC + Tron; Stellar next; Solana conditional | Foundation; on-chain spike | Largest effort; can overlap m2.2 |
| 6 | **m2.4 completion** | Backfill, retries, pending inbox, observability | m2.1–m2.3 | Close exit criteria |
| 7 | **m2.5** | Duplicate/transfer suggestions, confirm/reject | m2.4; ≥2 sources; own-address registry | Needs cross-source data |
| 8 | Post-core | MEXC, Nvio CSV, banks, aggregators | Stable core | P1/P2/P3 |

## Architecture summary

The engine is **pull-based, account-centric and at-least-once**, with idempotent
writes and visible runs. One `sync_sources` row is one provider account or public
address; multiple rows per provider are allowed. See `05-sync-engine.md` for schema,
state machine, API codes and tests.

| Concern | V2 design |
| --- | --- |
| **Source identity** | Unique `(owner, provider, account_fingerprint)`; wallets one address/xpub per network; no private keys |
| **Engine** | tokio + MySQL lease on one EC2; one run per source; global 2/provider 1–2; cursor after items |
| **Adapters** | MP OAuth/report, Bitso HMAC/ledger, on-chain indexers; normalize into `transactions`, `investment_ops`, `balance_snapshots` |
| **Idempotency** | `UNIQUE(owner_id, source, external_id)`; account-namespaced IDs; re-sync never updates financial rows; duplicates are items; soft deletes keep key |
| **Pending rows** | `status='pending'`; dashboards exclude until approved; bulk-confirm 1–500; suggested category |
| **Dedup / transfers** | `transaction_matches`; duplicates ±1 day, transfers ±3; auto-link only exact reference/amount/currency/date; debit becomes transfer, credit soft-deleted |
| **Secrets** | Per-source DEK, XChaCha20-Poly1305; env KEK now, KMS later; AAD binds owner/source; decrypt only in worker |
| **Scheduling** | MP daily; Bitso 15–30 min; wallets balances hourly, history 6 h; polling default, webhooks deferred |
| **Observability** | `sync_runs`/`sync_items` authoritative; tracing, metrics, alerts; retention 180/90/30/30 days |

Flow: connect/validate → encrypt → schedule or manual trigger → lease → fetch →
pending writes → cursor → run log → inbox → match suggestions. Provider
corrections become review items; reconciliation adjusts balances, not synced rows.

## Decisions to lock before Phase-2 plans

1. **Read-only absolute.** No writes, trading, withdrawals, seeds/private keys,
   scraping, email or PDF-first pipelines.
2. **CSV canonical.** Extend m1.7; precedence API > import > manual.
3. **Foundation first.** Split m2.4; m2.11 cipher with foundation; update roadmap
   dependencies.
4. **MP ledger.** All-transactions report; search enriches; Released money
   reconciles; ambiguous SPEI pending.
5. **Bitso key.** Test read-only; Place orders only if needed, withdrawals/security
   off, EIP allowlisted.
6. **Wallet MVP.** EVM ETH + BTC + Tron; Stellar next; Solana conditional; indexers
   not aggregators; xpub encrypted.
7. **Pending semantics.** Exclude from dashboards until approved; m1.6 sign-off.
8. **Matching.** Suggestions; exact-reference auto-link; rejections suppress
   repeats.
9. **Polling/budgets.** Polling default; webhooks deferred; honor limits; no
   parallel account calls.
10. **Source scope.** Revolut CSV; MEXC later; banks CSV; aggregators 2027
    BYO-key; Nvio part of Bitso.
11. **Secrets.** Env KEK + per-source DEK now, KMS later; no secret returned;
    disconnect deletes ciphertext.

## Cross-cutting risks

| Risk | Why it matters | Mitigation |
| --- | --- | --- |
| **Provider ToS and rate limits** | MP limits unpublished; Bitso 24-h lockout; Etherscan/MEXC budgets; free tiers may be personal/research | Conservative budgets, backoff, `Retry-After`, circuit breaker, ToS review |
| **Credential security** | MP tokens may write; Bitso Place orders can trade; xpub reveals graph; server compromise | GET-only, least privilege, withdrawals off, IP allowlist, per-source DEK, redacted logs |
| **Personal-account limitations** | MP seller-oriented; card/yields may be invisible; Bitso endpoints untested; Revolut no API | Spike first; CSV fallback; label coverage |
| **Address rotation and privacy** | Tangem rotates BTC; Phantom may be address-only; providers learn portfolio | xpub gap scan/rescan; per-network providers; encrypted xpubs |
| **False-positive transfer matching** | Salary, refunds or P2P can look like own transfers | Filters, scoring, exact-reference auto-link, pending review, rejection memory |
| **Provider deprecations** | `bitsors` broken by nonce v2; Etherscan tiers; Zapper shutdown; BCrypt webhooks | Thin clients, adapter isolation, contract tests, fallbacks |
| **Mexico availability** | Revolut Business absent; open finance unpublished; Syncfy/Finerio gated; Nu/Klar gaps | CSV now; no aggregator dependency; revisit 2027 |

## Research index

| File | One-line description | Status |
| --- | --- | --- |
| [`01-mercado-pago.md`](./01-mercado-pago.md) | Report-first OAuth; personal-account coverage is the top uncertainty | research complete |
| [`02-bitso.md`](./02-bitso.md) | HMAC ledger sync, permissions, fixed IP, Nvio-as-Bitso | research complete |
| [`03-onchain-wallets.md`](./03-onchain-wallets.md) | Per-network indexers, address/xpub management, MVP scope | research complete |
| [`04-revolut-and-other-sources.md`](./04-revolut-and-other-sources.md) | Revolut CSV, MEXC API + CSV, banks/aggregators, CSV contract | research complete |
| [`05-sync-engine.md`](./05-sync-engine.md) | Engine, data model, idempotency, pending/matching, secrets, testing | research complete; design proposed |

## Open questions

1. **Mercado Pago:** Does a pure personal account get credentials and the full
   report? Card/yields by API? Does `read` block writes? Total lookback and
   timezone? Confidence is **medium** for personal coverage, **low** for
   card/yields.
2. **Bitso:** Does `/ledger/` work read-only? Are fundings/withdrawals available
   to personal accounts? How are Earn, pending, failed and refunded movements
   represented? Stable account ID? Nvio-only statements? IP format, shared limits,
   early-access MCP?
3. **On-chain:** Asset/network/wallet inventory? Tangem Dynamic Addresses? Phantom
   xpub/BTC rotation? Etherscan PRO token balances? Stellar's ~1-year history?
   Solana cost? Multi-user ToS?
4. **Revolut:** Exact Mexican header, maximum period, Pockets/interest/fees/
   cashback? Business/API in 2027?
5. **MEXC:** Horizon one month, 540 days or three years? CSV contents? Deposit/
   withdrawal permissions?
6. **Banks/aggregators:** Syncfy/Finerio single-user and Nu/Klar/Revolut coverage?
   Belvo still selling Mexican bank data? Open-finance timing? PDF parsing?
7. **Sync engine:** m1.6 pending exclusion? Auto-link threshold? Chains V2 can
   promise? Raw payload retention? KMS timing?
