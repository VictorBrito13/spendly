# On-chain wallet syncing (read-only) — Tangem, Phantom and other public addresses

Status: **research draft** (2026-12-05)
Scope: V2 UC-12 (register public addresses), UC-13 (sync), UC-15 (internal
transfers). Extends `docs/use-cases-and-research.md` Topic 3.

> **Read-only, always.** Spendly stores public addresses and, optionally, an
> xpub. It never accepts, derives, stores or transmits a seed phrase or private
> key, and never signs or broadcasts a transaction.

---

## Verdict

Use **per-network indexers**, not a portfolio aggregator, as the primary source.
Aggregators hide classification detail, send every address to one third party,
and are hard to reconcile with Spendly's cost-basis model.

| Network | Primary | Fallback | Why |
| --- | --- | --- | --- |
| EVM | Etherscan API V2 | Blockscout | One key/schema; Blockscout covers chains Etherscan now charges for |
| Bitcoin | mempool.space/Esplora + local xpub derivation | Blockchain.com xpub | Esplora is self-hostable; providers never see the xpub |
| Tron | TronGrid V1 | — | Only mainstream indexed TRC-20 history |
| Stellar | Horizon | Self-hosted Horizon | Public Horizon keeps ~1 year |
| Solana | Helius | Alchemy/QuickNode | Parsed history is the practical path |

**MVP:** EVM Ethereum + Bitcoin + Tron covers eight of nine sheet assets (all but
XLM) and likely Tangem holdings. Add Stellar next; add Solana only if Phantom
holds SOL/SPL. Balance-first, history async; own-address set for self-transfers;
exchange reconciliation by tx hash; idempotent syncs. **Effort: 6–8 weeks for one
developer**, including classification and UI.

Topic 3 updates: Etherscan's free tier now excludes Base/OP/BNB/HyperEVM and full
ERC-20 balances are PRO; Phantom still has no Tron/Stellar; Stellar's public
Horizon keeps ~1 year; Zapper shut down; Moralis has no free plan.

---

## 1. Wallet topology

| Wallet | Relevant networks | Address model | xpub |
| --- | --- | --- | --- |
| **Tangem** | BTC, ETH+ERC-20, Tron+TRC-20, Stellar, Solana, Polygon, Base; 104 networks | One address on account chains; many receive/change addresses on UTXO chains | Yes, per coin, card tap; cannot be revoked independently |
| **Phantom** | Solana, Ethereum, Base, Polygon, Bitcoin, BNB, HyperEVM, Robinhood Chain, Arc | One per account; Bitcoin Native SegWit/Taproot | No documented export; treat as address-only |

Tangem's Dynamic Addresses are **off by default** [35], create a fresh receive
address per incoming tx, and work only for Native SegWit `bc1` [3]. The balance is the sum
across derived addresses. Paths are BIP44-style (`m/84'/0'/0'/0/index` for
receive, `.../1/index` for change); read the script type/path from the export and
verify the first address before scanning. Phantom cannot add custom networks, so
verify its current list at integration time. Sources: [1]–[6].

| Chain | Format | Validation |
| --- | --- | --- |
| EVM | `0x` + 40 hex | EIP-55 checksum; same address on every EVM chain, so store `chain_id` |
| Bitcoin | `bc1…`, `1…`, `3…` | Base58Check/Bech32; network prefix |
| Tron | Base58Check, starts `T` | Decode + checksum |
| Stellar | StrKey, starts `G` | StrKey checksum; exchange deposits may need a memo |
| Solana | Base58, 32–44 chars | Decode to 32-byte key; no checksum |

**Asset → network → likely wallet** (inferred): BTC→Bitcoin→Tangem; ETH→Ethereum→either;
USDC→Ethereum/Polygon/Base/Solana/Tron→either; USDT→Ethereum/Tron/Solana→Tangem;
TRX→Tron→Tangem; XLM→Stellar→Tangem; LINK/PAXG/XAUT→Ethereum→either. USDC/USDT
are **network-ambiguous**, so require a network choice. SOL/SPL is not in the
sheet but is the main Phantom use case.

---

## 2. Provider landscape (2026)

| Provider | Free tier / auth | Fit |
| --- | --- | --- |
| [Etherscan V2][7] | 3 req/s, 100k/day [25], 44/55 chains [7], attribution [26] | One key for 50+ EVM chains; token balances PRO [27]; Base/OP/BNB/HyperEVM paid |
| [Blockscout][8] | 100k credits/day, 5 req/s, all chains | Etherscan-compatible plus REST v2 |
| [Alchemy][9] | 30M CU/month, 15 req/s | EVM + Solana; balances, transfers, webhooks |
| [Infura][36] | 3M credits/day, 500 credits/s | EVM RPC only; no indexed history |
| [QuickNode][37] | 1-month trial, 10M credits, 15 req/s | Multi-chain RPC + Streams; paid $49 |
| [Moralis][10] | No free plan; from $149/mo | Decoded history, Streams |
| [GoldRush][11] | 14-day trial, 25k credits | Decoded multichain history |
| [CoinStats][12] | 20k credits/mo, 2 req/s | 120+ chains [33]; tx 30 credits, balance 40 |
| [Tatum][13] | 100k lifetime credits, 3 req/s | 100+ chains [34]; RPC + data APIs |
| [DeBank][14] | Paid; 1M units/$200 | EVM/DeFi portfolio, not full history |
| [Zapper][15] | — | **Shut down 2026-08-03** |
| [Mesh][16] | Contract; Link SDK | Connectivity/transfers, not an indexer |
| [mempool.space][17] / [Esplora][18] | Keyless, rate-limited [32]; self-host | Bitcoin history, 25 confirmed/page |
| [Blockchain.com][19] | Keyless, low rate [32] | Bitcoin **xpub** in `multiaddr`/`balance`/`unspent` |
| [TronGrid][20] | 3M credits/day, 500 credits/s | Indexed TRC-20 history [28] |
| [Horizon][21] | Public; ~3,600 req/h [secondary][22] | **~1 year of history**; 200/page |
| [Helius][23] | 1M credits/mo, 10 req/s | Parsed Solana history; 10 credits/100 tx [30] |
| [Solana public RPC][24] | Shared, 429 when busy | Not for production |

Free tiers are development budgets; multi-user needs a shared rate budget.
Phantom has no documented public history API; read its Solana address through
Helius like any other address.

---

## 3. Asset → network → provider → endpoint

| Asset / network | Primary | Endpoint(s) | Fallback |
| --- | --- | --- | --- |
| BTC / Bitcoin | mempool.space/Esplora | `/api/address/:addr`, `/api/address/:addr/txs/chain?after_txid=…`, `/utxo`, `/api/tx/:txid` | Blockchain.com `multiaddr?active=<xpub>` |
| ETH / Ethereum | Etherscan V2 | `?chainid=1&module=account&action=balance`, `txlist`, `txlistinternal`, `tokentx` | Blockscout |
| LINK/PAXG/XAUT/USDC/USDT / Ethereum | Etherscan V2 | `tokentx` filtered by contract; `balance` for gas | Blockscout `/api/v2/addresses/{hash}/token-balances` |
| USDC / Polygon or Base | Etherscan (Polygon) / Blockscout (Base) | `chainid=137` / `chain_id=8453` | Alchemy |
| TRX, USDT / Tron | TronGrid | `/v1/accounts/{addr}`; `/v1/accounts/{addr}/transactions/trc20?limit=200&contract_address=TR7NH…` | — |
| XLM / Stellar | Horizon | `/accounts/{id}`, `/accounts/{id}/payments?limit=200&order=asc`, `/transactions?cursor=…` | Self-hosted Horizon |
| SOL, USDC / Solana | Helius | `getTransactionsForAddress`, `getTokenAccountsByOwner`, `getBalance` | Alchemy Solana |

```bash
curl "https://api.etherscan.io/v2/api?chainid=1&module=account&action=tokentx\
&address=0x...&page=1&offset=100&sort=desc&apikey=$KEY"
```

Etherscan's free `tokentx` history is usable, but the free tier does **not**
return the full ERC-20 balance list (`addresstokenbalance` is PRO [27]). Do not rebuild
balances by replaying transfers: missing starting balances, spam tokens and
self-transfers make that fragile. Use Blockscout/Alchemy for balances or pay for
Etherscan Standard.

---

## 4. Capability matrix

| EVM provider | Native | ERC-20 bal | History | Internal | Transfers | Fees | Depth |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Etherscan V2 | yes | no (PRO) | yes | yes | yes | yes | full |
| Blockscout | yes | yes | yes | yes | yes | yes | instance |
| Alchemy | yes | yes | yes | yes | yes | yes | full |
| Moralis | yes | yes | yes | yes | yes | yes | full |
| GoldRush | yes | yes | yes | yes | yes | yes | full |
| CoinStats | yes | yes | yes | partial | yes | yes | full |
| Tatum | yes | yes | yes | partial | yes | yes | full |
| DeBank | yes | yes | partial | no | partial | no | snapshot |

| Network / provider | Native | Tokens | History | Internal | Fees | Depth |
| --- | --- | --- | --- | --- | --- | --- |
| Bitcoin / mempool or Esplora | yes | n/a | yes | n/a | yes | full |
| Bitcoin / Blockchain.com | yes | n/a | yes (xpub) | n/a | yes | full |
| Tron / TronGrid | yes | TRC-20 | yes | yes | yes | full |
| Stellar / Horizon | yes | assets | yes | no | yes | **~1 year** |
| Solana / Helius | yes | SPL | parsed | partial | yes | full |
| Solana / public RPC | yes | SPL | signatures only | partial | yes | full/expensive |

Pagination: Etherscan/Blockscout page-offset (use block ranges for long
histories); Alchemy `pageKey`; Moralis cursor; mempool `after_txid`; TronGrid
`fingerprint`; Horizon `paging_token` [29]; Helius/Solana `before`/`until`.
Push: Alchemy, Moralis, Tatum, Helius and mempool offer webhooks/WebSocket;
Etherscan, Blockscout and TronGrid are polling. Polling with backoff is enough
for MVP.

---

## 5. Mapping on-chain activity to Spendly

**Core rule: treat on-chain activity as investment activity, not income or
expense.** A crypto receipt is not salary by default; a send is not spending.
Book it in `investment_ops` and `balance_snapshots`; use `transactions` only for
fiat cash flow. If a receipt is payment for work, the user reclassifies it as
income. This preserves the sheet's rule that buying/selling investments is not
income.

| On-chain event | Spendly record | Rules |
| --- | --- | --- |
| Native/token received externally | `investment_ops` `transfer`, positive | `fiat_amount` only with cost basis; else market `price_usd`, flag inferred |
| Native/token sent externally | `investment_ops` `transfer`, negative | Link to exchange deposit; merchant payment = sell + expense (defer) |
| DEX swap | `conversion_out` + `conversion_in` via `conversion_id` | `fiat_amount` = outgoing USD value; `fee_usd` = gas + protocol fee |
| Gas/network fee | `investment_ops.fee_usd` on parent | Native token × tx-time price; no second MXN expense |
| Staking/yield | `yield`; stake/unstake = `transfer` | MVP: simple rewards only |
| Approval / NFT | ignore/quarantine | No fungible balance change; NFTs out of scope |
| Own wallet → own wallet | one `transfer`, `custodian_id` → `custodian_to_id` | Suppress both legs; no income/expense |
| Exchange withdrawal/deposit | one `transfer` | Reconcile by tx hash |

`investment_ops` already supports `conversion_in/out`, `custodian_to_id` and
`UNIQUE(owner_id, source, external_id)` (`docs/develop/database/erd.md`).

**Cost basis caveat:** the chain proves quantity and time, not the MXN price
paid. Mark on-chain receipts `pending` until matched to an exchange trade,
manual entry or sheet import.

---

## 6. Self-transfer detection and reconciliation

Build an **own-address set** keyed by `(chain, normalized_address)` and compute
net delta per asset:

1. **UTXO:** sum own inputs/outputs; change to own addresses is not income. Net
   zero → self-transfer (ignore); net negative with an external output → outflow.
2. **EVM native/tokens:** both sides own → internal; only `to` own → inflow; only
   `from` own → outflow. Check internal traces for contract-routed ETH.
3. **Bridge:** chain A outflow + chain B inflow; link by asset, amount and
   ~30-minute window. Unlinked → two flagged transfers.
4. **Exchange:** exact tx-hash match first; otherwise suggest by asset, amount
   and ±10 min and require confirmation. Never book both an exchange withdrawal
   and its on-chain receipt.
5. **Address poisoning:** exact string match only.

External ID: `{chain}:{tx_hash}:{log_index}:{asset}:{direction}`; for UTXO net
events `{chain}:{txid}:{asset}:{net}`. The existing unique key makes re-syncs
idempotent.

---

## 7. Address and xpub management

| Table | Purpose | Key fields |
| --- | --- | --- |
| `wallet_addresses` | One row per address/chain; many per custodian | `owner_id`, `custodian_id`, `chain`, `address`, `label`; unique `(owner_id, chain, address)` |
| `wallet_xpubs` | Optional xpub per UTXO account | `owner_id`, `chain`, `xpub`, `script_type`, `account_path`, `gap_limit`, `encrypted` |
| `sync_checkpoints` | Per-source cursor | `source_id`, `chain`, `cursor_type`, `cursor_value`, `last_block` |

Rules: multiple addresses per network; user-editable labels; scan BIP44
receive/change branches with a 20-address gap limit [31] and persist the highest used
index; Tangem Dynamic Addresses may add addresses, so rescan each sync; Phantom
is address-only. An xpub cannot spend funds but reveals all current/future
addresses and the full graph; it cannot be rotated without a new wallet, and must
be encrypted, never logged, never returned by the API and never exposed to
`super_admin`. Reject `xprv`, WIF
keys and 12/24-word phrases at the API boundary.

---

## 8. Sync strategy

**Balance-first, history second.** On connect, read balances, write
`balance_snapshots`, show the portfolio, then queue history backfill ("history
syncing"). This avoids a blank portfolio and gives reconciliation a source of
truth.

| Network | Balance read | Cursor | Backfill | Confirmations |
| --- | --- | --- | --- | --- |
| EVM | native + token balances | last scanned block | 24 months | finalized (~64) |
| Bitcoin | UTXO sum over own addresses | `after_txid` + height | 24 months/full xpub | 6 blocks |
| Tron | `/v1/accounts/{addr}` | `fingerprint` | 24 months | only_confirmed |
| Stellar | `/accounts/{id}` | `paging_token` | 12 months (public) | closed ledger |
| Solana | `getBalance` + token accounts | `before` signature | 12 months | finalized |

Reorgs: store height/hash/confirmations, re-scan an overlap (64 EVM, 6 BTC),
mark orphaned rows instead of deleting, refresh snapshots. Tron uses solidified
data, Solana `finalized`, Stellar closed ledgers. Idempotency: upsert on the
external ID, hash payloads, skip unchanged rows, log in `sync_runs`. Spam:
contract allowlist; quarantine unknown tokens; never value them; ignore NFTs.
Schedule balances hourly, history every 6 hours; one worker per provider with
backoff on 429.

---

## 9. Pricing and valuation

- Use `price_snapshots`; never trust provider `quote`/USD values (spam tokens can
  fake prices).
- Value holdings at the latest snapshot; value operations at the nearest snapshot
  to the block timestamp. The prices plan only guarantees current quotes and
  defers historical backfill to m2.7 (`05-prices.md`); mark inferred prices until
  then.
- Gas is paid in the native token (BTC/ETH/TRX/XLM/SOL); price it at tx time and
  store `fee_usd` on the op. Do not add a second MXN expense.
- Stablecoins: $1.00 with a 0.98–1.02 depeg guard. PAXG/XAUT: catalog price, not
  a DEX pool.
- Daily `balance_snapshots` feed the portfolio; `investment_ops` feeds PNL. When
  they diverge, create an explicit reconciliation adjustment (UC-25).

---

## 10. Security, privacy and terms

- **No key material:** reject seed phrases/private keys; allow only addresses and
  xpubs. No signing, WalletConnect or broadcast.
- **xpub:** encrypt at rest, mask in UI/logs, never send to a provider, never
  expose to `super_admin`, delete with the wallet.
- **Addresses:** personal data; scope by `owner_id`, mask logs, include in
  export/delete.
- **Provider keys:** server-side, per environment, rotated, never in the frontend.
- **Privacy:** each queried provider learns the address/portfolio. Prefer
  per-network providers, derive xpub addresses locally, consider self-hosted
  Esplora/Blockscout later. Avoid sending the full address set to one aggregator.

Terms to verify: Etherscan free is personal/research with attribution ([26]);
Blockscout is credit-metered ([8]); TronGrid production should send a key ([20]);
public Stellar Horizon is rate-limited and truncates history ([21]); Solana public
RPC is not for production ([24]); CoinStats/Moralis/Tatum free tiers may restrict
commercial use ([12], [10], [13]). Confirm before treating Spendly as multi-user
SaaS.

---

## 11. Recommended MVP and effort

| Phase | Scope | Effort | Exit |
| --- | --- | --- | --- |
| A. Foundation | tables, address validation, xpub/gap scan, adapter trait, sync runs | ~1 week | Add an xpub/address; see balances; logged run |
| B. EVM+BTC+Tron | Etherscan/Blockscout, Esplora, TronGrid, allowlist | ~3 weeks | Eight sheet assets synced |
| C. Stellar+Solana | Horizon 1-year backfill; Helius parsed history | ~1–2 weeks | XLM, SOL/SPL if confirmed |
| D. Classification | self-transfers, exchange matching, conversions, spam, reconciliation UI | ~2 weeks | Wallet-to-wallet and Bitso/MEXC withdrawal = one transfer |

**Defer:** aggregators as primary, DeFi positions, staking accounting, NFT
valuation, webhooks, Base/OP unless held, xpub rotation beyond the gap limit, tax
export. **Total: 6–8 weeks.**

---

## 12. Risks and open questions

| Risk/question | Why it matters | Next step |
| --- | --- | --- |
| Which asset lives on which network/wallet? | Wrong network reads zero; USDC/USDT ambiguous | One-time inventory |
| Tangem Dynamic Addresses enabled? | Single address is incomplete if on | Check setting; scan xpub |
| Phantom BTC rotation/xpub? | Address-only sync may miss addresses | Confirm in app |
| Etherscan token balances PRO | `tokentx` alone gives unreliable balances | Blockscout/Alchemy or paid |
| Stellar 1-year history | Older XLM invisible | Self-host Horizon |
| Solana history cost | Signature+tx calls are expensive | Helius; credit cap |
| Provider ToS for multi-user | Free tiers may be personal/research | Legal review; paid tiers |
| Cost basis from chain | Chain does not prove MXN price | Match exchange trades |
| Reorg/spam/poisoning | Corrupt balances; fake tokens pollute data | Overlap scans; allowlist; exact match |

---

## Sources

All accessed **2026-12-05**. Provider docs unless marked `[secondary]`.

1. [Tangem networks][1]
2. [Tangem xpub][2]
3. [Tangem Dynamic Addresses][3]
4. [Tangem paths/accounts][4]
5. [Phantom networks][5]
6. [Phantom no custom networks][6]
7. [Etherscan supported chains][7]
8. [Blockscout API][8]
9. [Alchemy pricing][9]
10. [Moralis pricing][10]
11. [GoldRush pricing][11]
12. [CoinStats rate limits][12]
13. [Tatum pricing][13]
14. [DeBank Cloud][14]
15. [Zapper shutdown][15]
16. [Mesh][16]
17. [mempool.space API][17]
18. [Esplora API][18]
19. [Blockchain.com API][19]
20. [TronGrid rate limits][20]
21. [Stellar Horizon][21]
22. [Stellar rate limits][22] `[secondary]`
23. [Helius pricing][23]
24. [Solana RPC][24]
25. [Etherscan rate limits][25]
26. [Etherscan API pricing][26]
27. [Etherscan wallet API][27]
28. [TronGrid TRC-20 history][28]
29. [Stellar pagination][29]
30. [Helius credits][30]
31. [BIP44 gap limit][31]
32. [Bitcoin explorer API comparison][32] `[secondary]`
33. [CoinStats API overview][33]
34. [Tatum supported blockchains][34]
35. [Tangem Dynamic Addresses announcement][35]
36. [Infura pricing][36]
37. [QuickNode pricing][37]

[1]: https://tangem.com/en/help-center/coinstokens
[2]: https://tangem.com/en/blog/post/get-xpub-key-in-tangem/
[3]: https://tangem.com/en/help-center/fund-transfers/dynamic-addresses
[4]: https://tangem.com/en/learning-hub/post/tangem-transaction-history-for-taxes
[5]: https://help.phantom.com/articles/supported-networks-chains-in-phantom-41372840389651
[6]: https://help.phantom.com/hc/en-us/articles/46595961428627-Can-I-manually-add-a-network-to-Phantom
[7]: https://docs.etherscan.io/supported-chains
[8]: https://docs.blockscout.com/devs/apis/rest
[9]: https://www.alchemy.com/pricing
[10]: https://docs.moralis.com/get-started/pricing
[11]: https://goldrush.dev/pricing
[12]: https://coinstats.app/api-docs/rate-limits
[13]: https://tatum.io/pricing
[14]: https://cloud.debank.com/docs/api
[15]: https://zapper.xyz/
[16]: https://docs.meshconnect.com/resources/supported-tokens
[17]: https://mempool.space/docs/api
[18]: https://github.com/Blockstream/esplora/blob/master/API.md
[19]: https://www.blockchain.com/explorer/api/blockchain_api
[20]: https://developers.tron.network/reference/rate-limits
[21]: https://developers.stellar.org/docs/data/apis/horizon
[22]: https://apis.io/rate-limits/stellar/stellar-rate-limits
[23]: https://www.helius.dev/pricing
[24]: https://solana.com/docs/rpc
[25]: https://docs.etherscan.io/rate-limits
[26]: https://etherscan.io/api/pricing
[27]: https://docs.etherscan.io/resources/wallet-and-portfolio.md
[28]: https://developers.tron.network/docs/get-trc20-transaction-history
[29]: https://developers.stellar.org/docs/data/apis/horizon/api-reference/structure/pagination
[30]: https://www.helius.dev/docs/billing/credits
[31]: https://github.com/bitcoin/bips/blob/master/bip-0044.mediawiki
[32]: https://www.spark.money/tools/bitcoin-block-explorer-api-comparison
[33]: https://coinstats.app/api
[34]: https://docs.tatum.io/docs/supported-blockchains
[35]: https://tangem.com/en/blog/post/dynamic-address-utxo/
[36]: https://www.infura.io/pricing
[37]: https://www.quicknode.com/pricing
