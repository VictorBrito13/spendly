# 11. On-chain Wallets — Plan

Status: **planned** (2026-12-05)
Roadmap ref: `m2.3` — `docs/develop/project/roadmap.md`
Sources of truth: `docs/develop/project/research/03-onchain-wallets.md` (provider
matrix, mapping, xpub rules), `research/05-sync-engine.md` (§2/§3/§9),
`docs/develop/project/plans/08-sync-foundation.md` (**frozen contracts**),
`03-transactions.md`, `04-investments.md` (op/balance semantics),
`docs/develop/database/erd.md`, `docs/development-standard.md` (§§1–8).

> **Read-only, always.** Spendly stores public addresses and, optionally, an
> xpub. It never accepts, derives, stores or transmits a seed phrase or private
> key, and never signs or broadcasts a transaction.

## Goal

Sync public wallet activity for **EVM Ethereum, Bitcoin and Tron** into Spendly
through the frozen 08 engine: balances into `balance_snapshots` (`source='api'`)
and movements into `pending` investment ops / transactions, so the portfolio and
reconciliation stop depending on manual entry for self-custodied holdings. One
`sync_sources` row is one address (or xpub) on one network; multiple rows per
wallet are expected.

## Scope

- Use cases: **UC-12** (register public addresses), the wallet slice of
  **UC-13** (sync), groundwork for **UC-15** (internal transfers — detection
  itself is 12's, via `source_addresses`).
- In scope:
  - A **`ChainExplorer` sub-port** (this plan owns it; it composes the frozen
    `SyncSource` for `Provider::Onchain`, `AuthKind::PublicAddress`).
  - Three adapters: **Etherscan V2** (ETH + ERC-20, one key, block-range
    pagination), **Esplora/mempool.space** (BTC, `after_txid` pagination,
    **xpub gap-scan** for Tangem-style address rotation), **TronGrid**
    (TRX/TRC-20, `fingerprint` pagination).
  - Connect flow: network + address (+ optional xpub) with format validation
    and a light probe; connecting auto-registers the address in
    `source_addresses`; xpub is stored **only inside the encrypted
    `SourceConfig::Wallet`**.
  - Two-stream cursor policy inside the frozen cursor JSON: **balances hourly,
    history gated ~6 h**; `fetch` may return an empty batch with a non-null
    cursor when a stream is not due.
  - Normalization: native and token transfers, UTXO net events, gas fees,
    balance snapshots; block/ledger timestamps → `America/Mexico_City`
    (UTC-6 fixed) calendar dates.
  - Reorg safety: only confirmed/finalized data plus a fixed overlap re-scan
    (EVM 64 blocks, BTC 6, Tron solidified-only), relying on the unique key.
  - Spam/unknown assets: value only the catalog allowlist (per-network contract
    addresses for USDT/USDC/LINK/PAXG/XAUT + natives); unknown token contracts
    are `skipped` items (`unknown_asset`), never fatal, never valued.
  - Frontend slice: `features/connections/onchain/**` only.
- Out of scope / deferred:
  - **Stellar and Solana adapters** (next increment; the `ChainExplorer` port is
    built so they slot in — research: public Horizon keeps ~1 year; Helius is
    the practical Solana path).
  - DEX swap deep decoding (a swap is captured as its transfer legs; the
    `conversion` classification is deferred), NFTs, approvals, webhooks,
    staking accounting beyond simple rewards, Base/OP/Polygon unless held.
  - Aggregators as primary source (rejected in research); private keys/seeds
    ever; any signing/broadcast.
- **Data model: NO migrations.** `0009_sync_foundation.sql` delivers
  `sync_sources` (with `network`/`address` columns and the
  `eth|btc|tron` CHECK), `source_addresses`, and the target-table columns.
  **Adding a network is a migration** on the `source_addresses` and
  `sync_sources` CHECKs (DB is the source of truth).

## Dependencies

- **Requires:** 08 (contracts, secrets, scheduler) — Wave A gate; m1.2 catalogs
  (`assets`, `custodians`); `balance_snapshots` from `0005`
  (`UNIQUE(owner_id, date, custodian_id, asset_id, source)`,
  `source='api'` allowed); `reqwest`/rustls from 05.
- **Enables:** 12's matching (consumes `source_addresses` + emitted ops) and
  later Stellar/Solana adapters.

## Execution model (sub-agent oriented)

Wave B, parallel with 09/10. This plan owns exactly:

- `apps/backend/src/features/onchain/**`
- `apps/backend/tests/features/onchain/**`
- `apps/frontend/src/features/connections/onchain/**`

Everything else (shared files, env vars, Cargo) goes through *Merge-agent
additions*. Contracts come from 08 and are not edited here.

## Design

### Domain (`features/onchain/domain/`)

Files: `explorer.rs` (port), `network.rs`, `activity.rs`, `error.rs`, `mod.rs`.

```text
Network = Eth | Btc | Tron                         // eth | btc | tron (mirrors 0009 CHECKs)

#[async_trait]
pub trait ChainExplorer: Send + Sync {
    fn network(&self) -> Network;
    /// Paged activity for one address (or the xpub-derived address set).
    /// Only confirmed/finalized data. Returns page items + next page marker.
    async fn address_activity(&self, address: &str, page: Option<&PageCursor>)
        -> Result<ActivityPage, ExplorerError>;
    /// Native + token balances for the address set (BTC = UTXO sum).
    async fn address_balances(&self, addresses: &[String])
        -> Result<Vec<AssetBalance>, ExplorerError>;
}

pub struct ActivityPage { pub events: Vec<ChainEvent>, pub next: Option<PageCursor> }
pub struct ChainEvent {                       // provider-shaped, pre-normalization
    pub tx_hash: String,
    pub log_or_vout: Option<String>,          // ERC-20 log index / BTC vout / None
    pub direction: Direction,                 // In | Out
    pub asset: Option<ContractRef>,           // None = native
    pub amount: Decimal,
    pub fee_native: Option<Decimal>,          // gas / BTC fee, on the Out leg
    pub block_time: DateTime<Utc>,
    pub block: Option<u64>,
    pub counterparties: Vec<String>,          // other side addresses (for matching)
}
pub struct AssetBalance { pub asset: ContractRef, pub quantity: Decimal }
```

`ExplorerError = Unavailable | RateLimited { retry_after } | InvalidResponse |
InvalidAddress`. Contract addresses are a per-network allowlist table
(`USDT`, `USDC`, `LINK`, `PAXG`, `XAUT` on Ethereum; `USDT` on Tron; natives
`ETH`, `BTC`, `TRX`) matched case-insensitively against the global `assets`
catalog by symbol → `asset_symbol_hint`; anything else is skipped
(`unknown_asset`).

### Application (`features/onchain/application/`)

Files: `wallet_source.rs` (the `SyncSource` impl), `normalize.rs`,
`xpub.rs`, `mod.rs`.

- `OnchainSource implements SyncSource` (`provider = Onchain`,
  `auth_kind = PublicAddress`):
  - `validate(creds)` — format/checksum validation per network (EIP-55 for
    `0x…`, Bech32/Base58Check for BTC, Base58Check `T…` for Tron; xpub prefix
    checked, **`xprv`/WIF/seed phrases rejected at the boundary**), then a
    light probe (latest block or balance). Returns
    `provider_account_ref = normalized address`, or for xpub sources the
    xpub fingerprint (`sha256(xpub)` hex, ≤64 — the xpub itself never crosses
    the port as a non-secret ref).
  - `fetch(creds, cursor)` — cursor JSON:

    ```json
    { "history": { "since": "<block|txid|fingerprint>", "last_run_at": "...", "last_history_at": "..." },
      "balances": { "last_at": "..." } }
    ```

    Behavior: if `balances.last_at` is older than ~60 min → refresh balances
    (balance items); if `history.last_history_at` is older than ~6 h → one
    history pass (activity items); else return an empty batch with the same
    cursor. History pass = overlap re-scan (EVM 64 blocks / BTC 6 confs /
    Tron solidified) over the frozen pagination markers, then page-walk
    descending until the stored watermark or the 24-month default backfill
    (`backfill_from` from 0009) is reached.
- **xpub gap-scan (`xpub.rs`):** BIP44/84 receive + change branches, gap limit
  20, persisting the highest used index **inside the cursor JSON** (no schema);
  re-scan every history pass so Tangem Dynamic Addresses additions are found;
  the derived address set feeds both balance sums and UTXO net events. The
  xpub never leaves the process unencrypted and is never sent to a provider
  (BTC addresses are derived locally; Blockchain.com `multiaddr?active=xpub`
  is listed only as a documented fallback, off by default).
- **Normalization (`normalize.rs`):**
  - Received native/token → `NormalizedItem` `InvestmentOp`
    (`op_kind = transfer`, positive quantity, `fiat_amount = None` — the chain
    proves quantity, not price; cost basis is matched later). `fee = None`.
  - Sent native/token → `InvestmentOp` `transfer` negative, `fee` = gas/network
    fee converted at tx-time price context left to prices (`fee` carries the
    native-quantity fee; USD conversion belongs to the op layer).
  - BTC: net delta per tx across the source's address set; **net zero → item
    `skipped('self_transfer')`** (change to own addresses is not income); net
    negative with an external output → one Out event; net positive → one In.
  - EVM/Tron: both legs are emitted (`{dir}` in the external id); own→own
    collapse is 12's matching via `source_addresses` — never done here.
  - Balances → `NormalizedBalance` per (custodian, asset) → upsert
    `balance_snapshots (source='api')`, idempotent by the 0005 unique key.
  - `date` = block/ledger timestamp → `America/Mexico_City` (UTC-6 fixed).
  - `custodian_hint` = the custodian name chosen at connect (`credentials`
    field, e.g. `Tangem`, `Phantom`); unresolved → item error
    `custodian_missing` per 08.
- **External ids** (frozen table, 08): `onchain:{network}:{txhash}:{log_or_vout}:{dir}:{addr}`;
  BTC net events use `onchain:btc:{txid}:{vout_or_net}:{dir}:{addr}`.
- Address registration: on connect (and after each gap-scan that discovers new
  addresses) upsert into `source_addresses` via the frozen registry endpoints —
  12's matching and UC-15 depend on it.

### Adapters (`features/onchain/adapters/`)

Files: `explorer/etherscan_v2.rs`, `explorer/esplora.rs`, `explorer/trongrid.rs`,
`http.rs` (router/DTOs), `mod.rs`.

| Network | Provider | Endpoints (research §3) | Pagination | Confirmations |
| --- | --- | --- | --- | --- |
| eth | Etherscan V2 | `?chainid=1&module=account&action={balance,txlist,txlistinternal,tokentx}` | page/offset → block ranges for depth | finalized (~64 blocks overlap) |
| btc | Esplora/mempool.space | `/api/address/:addr(/txs/chain?after_txid=…)`, `/api/address/:addr/utxo`, `/api/tx/:txid` | `after_txid` | 6 blocks |
| tron | TronGrid | `/v1/accounts/{addr}`, `/v1/accounts/{addr}/transactions/trc20?limit=200&contract_address=…` | `fingerprint` | solidified only |

- EVM token balances: Etherscan free does **not** return the full ERC-20
  balance list (PRO per research) — the `eth` adapter reads native balance from
  Etherscan and token balances from **Blockscout** (`BLOCKSCOUT_BASE_URL`,
  optional env; `token-balances` REST) when configured; if absent, token
  balances are `skipped('balances_unavailable')` and `tokentx` deltas still
  sync (research §3 caveat, encoded).
- Provider HTTP: injected `reqwest` (30 s timeout, one bounded retry),
  `ETHERSCAN_API_KEY` in the query param per its API; TronGrid key in the
  header; mempool.space keyless. Budgets honored through 08's per-provider
  semaphore (onchain = 2) plus adapter-level pacing (Etherscan ~2 req/s,
  TronGrid soft limit); 429 → `RateLimited { retry_after }` mapped by 08.
- No addresses or xpubs in logs; provider errors sanitized (08 rule).

## API

Uses **only** the frozen generic set from 08 — no new routes. Connect body
(adapter-defined `credentials`):

```json
{ "provider": "onchain", "label": "Tangem BTC",
  "credentials": { "network": "btc", "address": "bc1…", "xpub": "zpub… (optional)",
                   "custodian": "Tangem" } }
```

- `validate` failures → `sync_credentials_invalid` (bad format/checksum,
  `xprv`/seed rejected) or `sync_provider_unavailable` (probe failure).
- `rotate` replaces the address/xpub; the old `source_addresses` row is
  released (source_id set NULL) and the new one registered.
- `custodian` must match a global custodian name; mismatch →
  `sync_validation_failed` at connect (fail fast, not per item).
- Reserved `/api/v1/sync/onchain/**` namespace: unused (reserved for a future
  explorer-webhook receiver; do not occupy).

## Security

- **No key material:** reject seeds/private keys/WIF/`xprv` at the DTO boundary
  (also reject `SPENDLY`-style checksum failures); no signing, no broadcast.
- **xpub:** encrypted at rest via the frozen `SecretCipher` (privacy-sensitive:
  reveals the address graph), never logged, never returned by any response,
  never sent to a provider, never exposed to `super_admin`; deleted on
  disconnect (08 overwrites ciphertext).
- **Addresses:** owner-scoped (`source_addresses`), masked in logs.
- **Provider keys:** env-only (`ETHERSCAN_API_KEY` required for the eth
  adapter; `TRONGRID_API_KEY`, `BLOCKSCOUT_BASE_URL`, `MEMPOOL_BASE_URL`
  optional) — merge-agent additions; redacted in `Debug` per 08.
- **Privacy:** per-network providers only (no aggregator); each provider learns
  only the queried address; audit events per the frozen list.
- **ToS notes:** Etherscan free tier is personal/research with attribution;
  TronGrid production expects a key; mempool.space is keyless/rate-limited.
  Budget guards assume these tiers; revisit before multi-tenant scale-out.

## Tests (BDD — write first)

Layout: `apps/backend/tests/features/onchain/{unit,integration}`; wiremock
(`wiremock` dev-dep from 08) for explorer contract tests; fake explorers in
integration; no live calls in CI.

### Unit (domain/application)

- given events from a fake explorer, when normalized, then external ids match
  the frozen pattern and dates are UTC-6 calendar dates.
- given a BTC tx whose inputs/outputs are all within the source address set,
  when synced, then the item is `skipped('self_transfer')` and no op is written.
- given a BTC tx with an external output, then exactly one Out event with the
  fee attached; net positive → one In event.
- given a gas fee on an Out leg, then the emitted op carries the fee and no
  second expense row is produced.
- given an unknown token contract, then item `skipped('unknown_asset')`, run
  partial, and no valuation.
- given an xpub with used indices 0..3, when the gap-scan runs with gap limit
  20, then exactly 23 addresses are derived and the cursor stores the highest
  used index; a later discovery extends the set without duplicate ids.
- given `SourceConfig::Wallet`, then `xprv`/WIF/12-word input →
  `CredentialsInvalid` before any provider call.
- given the cursor two-stream policy, then balances refresh hourly and history
  every ~6 h; an in-between fetch returns an empty batch with the same cursor.
- given the reorg overlap, then re-scanned blocks produce `duplicate` items,
  never new rows.

### Integration (`#[sqlx::test]`)

- given a connect with a valid `bc1…` address + xpub, then the source row
  stores the encrypted config, `network`/`address` columns, fingerprint, and a
  `source_addresses` row exists for the discovered addresses.
- given a fake explorer returning N events + balances, when the runner
  executes, then N pending ops + balance_snapshots exist with
  `sync_source_id` and `source='api'`; a second run yields zero new rows
  (all `duplicate`/`skipped`).
- given a disconnected source, then `source_addresses.source_id` is NULL and
  ciphertext is destroyed (08 behavior).
- given an unknown custodian name at connect, then `sync_validation_failed`.
- given a foreign owner, then 404 on get/rotate/trigger.

## Tasks

- [ ] BDD tests first (unit + integration skeletons above)
- [ ] Domain: `Network`, `ChainExplorer` port, `ChainEvent`, allowlist tables,
      `ExplorerError`
- [ ] Application: `OnchainSource` (`validate`/`fetch`, cursor policy),
      `normalize.rs`, `xpub.rs` (gap-scan, local derivation)
- [ ] Adapter EVM: Etherscan V2 (+ Blockscout balances fallback), txlist/
      tokentx parsing, block-range pagination, 64-block overlap
- [ ] Adapter BTC: Esplora (`after_txid`, UTXO balances), net-event logic,
      xpub gap-scan wiring
- [ ] Adapter Tron: TronGrid accounts/trc20, fingerprint pagination
- [ ] HTTP: connect DTO (network/address/xpub/custodian), error mapping
      (frozen codes), address registration calls
- [ ] Merge-agent: `shared/config.rs` + `.env.example` (`ETHERSCAN_API_KEY`,
      `TRONGRID_API_KEY`, `BLOCKSCOUT_BASE_URL`, `MEMPOOL_BASE_URL`)
- [ ] Unit + integration green; fmt/clippy/test gates; `cargo sqlx prepare`
      (no schema change; cache re-check)
- [ ] Frontend slice: `features/connections/onchain/**` — network selector,
      address/xpub form with validation, status/needs_reauth states, Spanish
      copy; MSW mocks + Vitest; e2e deferred to 12

## Acceptance criteria

- An address (or xpub) connects, validates and auto-registers its addresses in
  `source_addresses`; a full sync produces pending ops + `balance_snapshots
  (source='api')` with `sync_source_id` set.
- Re-running any sync creates **zero** duplicate target rows; reorg overlap
  yields duplicates/skips only.
- BTC own-address movements are skipped as self-transfers; EVM/Tron legs are
  emitted per-direction for 12 to collapse; gas fees land as op fees only.
- Unknown tokens are skipped (`unknown_asset`), never valued; only allowlisted
  sheet assets are normalized.
- The xpub is encrypted at rest, never logged/returned/sent, rejected as
  `xprv`/seed at the boundary, and destroyed on disconnect.
- No migrations were added; network extension requires a documented migration.
- Frozen 08 contracts are honored (`SyncSource`, cursor JSON, external_id,
  codes, audit); any deviation is an open question against 08, not silent.
- `cargo fmt --check`, `clippy -D warnings`, `cargo test --workspace` green;
  `.sqlx/` committed; frontend slice compiles with MSW.

## Merge-agent additions (parallel agents must not edit these)

- `apps/backend/src/shared/config.rs`: `etherscan_api_key`, `trongrid_api_key`,
  `blockscout_base_url`, `mempool_base_url` (redacted `Debug`).
- `.env.example`: the four variables above with shapes only.
- `apps/backend/src/features/mod.rs`: `pub mod onchain;`.
- `apps/backend/src/main.rs` / `shared/state.rs`: register the onchain adapter
  into the 08 `ProviderRegistry` (one-line, per 08's registry design).
- Nothing else: no migrations, no router edits, no Cargo runtime deps
  (reqwest already present).

## Open questions

1. **Tangem Dynamic Addresses / xpub export** — confirm the card's export
   (script type + path) with the owner's actual Tangem; default: BIP84 receive+
   change, gap 20, re-scan every history pass.
2. **Etherscan V2 token balances** — PRO-only per research; default: Blockscout
   fallback for token balances, `tokentx` deltas from Etherscan; re-evaluate a
   paid tier if balances stay incomplete.
3. **TronGrid key** — optional env; default: keyless with soft pacing until
   rate-limit evidence; add the key before multi-user load.
4. **BTC provider** — default mempool.space/Esplora; Blockchain.com
   `multiaddr?active=xpub` stays a documented, off-by-default fallback.
5. **Unknown-asset policy** — skip + `unknown_asset` item error (never value);
   revisit if the owner acquires assets outside the sheet allowlist.
6. **Swap classification** — captured as transfer legs now; `conversion_in/out`
   pairing deferred to 12/m2.5+ (needs cross-leg matching).
