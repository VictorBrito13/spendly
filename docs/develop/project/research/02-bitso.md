# 02. Bitso (and Nvio) — Integration Research

Status: **research complete** (2026-12-05)
Extends: `docs/use-cases-and-research.md` Topic 2. Resolves its questions on
permissions, Nvio, pagination, rate limits and the fixed IP; the permission test
and a few ledger semantics remain open. All sources accessed 2026-12-05.
Scope: read-only personal-account sync for Spendly V2. Spendly never moves funds.

## Verdict

**Feasible, but no documented true read-only key guarantees all transaction
data.** Bitso ties “view your transactions” and `/user_trades/` to the
write-capable **Place orders** permission. Spendly can be GET-only, but the
credential may need that scope. Test `/ledger/` with a read-only key; add a
trade-scoped key only if needed.

Recommended:

- Two IP-restricted keys: `spendly-read` (View balances + View account
  information) and, only if required, `spendly-trades` (Place orders + View
  balances). Never enable withdrawals or security actions.
- Use `/ledger/` canonically; enrich with `/user_trades/`, `/fundings/` and
  `/withdrawals/`. Never import one event twice.
- Treat **Nvio as part of Bitso**: “Bitso (Nvio)” is the same account’s MXN
  wallet/CLABE, not a second provider.
- Put EC2 behind an **Elastic IP** and allowlist it (Bitso accepts up to 5).
- Write a thin custom Rust client; `bitsors` is unmaintained and Nonce-v1 only.

## 1. Authentication and key model

HMAC-SHA256 over nonce + method + path/query + body; hex signature in
`Authorization` ([signed requests](https://docs.bitso.com/bitso-api/docs/create-signed-requests)):

```text
signature = hex(HMAC_SHA256(secret, nonce + METHOD + path_with_query + body))
Authorization: Bitso <key>:<nonce>:<signature>
```

| Item | Behaviour (2026) |
|---|---|
| Nonce | **Nonce v2**: 14–19 digits = 13-digit epoch ms + 1–6 digit salt. Nonce v1 was deprecated in Nov 2025 and is rejected ([nonce v2](https://docs.bitso.com/bitso-api/docs/nonce-v2-rollout)). |
| Key creation | Web only, 2FA required; secret shown once ([credentials](https://docs.bitso.com/bitso-api/docs/2-generate-your-api-credentials)). |
| Limits | Up to **6** keys; optional IP allowlist of **0–5** addresses; 2FA. |
| Permissions | Place orders; View balances; View account information; Perform security actions; Make withdrawals. |
| Withdrawal allowlist | If enabled, up to 5 destination addresses per crypto; irrelevant when disabled. |
| Rotation | Keys rarely expire; rotate and revoke manually ([Bitso](https://bitso.com/blog/how-keep-api-key-safely)). |

Support calls Buy/sell orders “trade and view your transactions”; Account
information includes the statement ([support](https://support.bitso.com/hc/en-us/articles/4415097148948-How-do-I-set-up-my-API-keys)).

## 2. Permission → endpoint matrix

“Confirmed” = official docs state it; “inferred” = follows from descriptions but
is not an endpoint contract; “untested” = verify in stage.

| Capability / endpoint | Permission | Confidence |
|---|---|---|
| `GET /v3/balance/` | View balances | Confirmed |
| `GET /v3/ledger/` (+ `/fees,/fundings,/trades,/withdrawals`) | View balances or View account information | **Untested** |
| `GET /v3/user_trades/` | Place orders | Confirmed |
| Trade data in `/ledger/trades/` | Place orders (likely) | **Inferred** |
| `GET /v3/fundings/` | View balances / account information | **Untested** |
| `GET /v3/withdrawals/` | View balances / account information | **Untested** |
| `GET /v3/fees` | View balances | **Inferred** |
| `GET /api/v4/currency_conversions/{id}` | Place orders (likely) | **Inferred** |
| `GET /v3/account_status/` | View account information | Confirmed |
| Write endpoints (orders, withdrawals, security) | Place orders / Make withdrawals / Perform security actions | Confirmed — never call |

Only `/ledger/`, `/fundings/` and `/withdrawals/` are ambiguous; `0202` means the
key lacks the scope.

### Is there a true read-only key?

**No documented key covers all transaction data without Place orders.** The best
read-only profile is **View balances + View account information**. It definitely reads
balances/account status; ledger, fundings and withdrawals must be tested. If it does, use it alone and skip `/user_trades/`
enrichment.

| Key profile | Can do | Residual risk |
|---|---|---|
| Read-only | Read balances/account; possibly ledger and funding history | Lowest. Use alone if the ledger test passes. |
| + Place orders | Read trades/open orders; place/cancel spot orders; no withdrawals or security changes | An attacker on the allowlisted host can trade at bad prices or transfer value via off-market/wash trades. No direct custody loss; if EC2 is compromised the IP allowlist does not help. |
| + Make withdrawals | Move funds out | **Never create.** |

With withdrawals off, maximum loss is trading loss, not the bank account. Place
orders may allow margin orders if a margin account is active; keep margin off and
monitor open orders. The allowlist blocks remote use but not server compromise:
encrypt the secret, redact logs, rotate, and alert on `0202`/`0213`.

## 3. Endpoint capability

No date-range filters exist on ledger, trades, fundings or withdrawals; page by
marker and stop by timestamp/id.

| Endpoint | Returns | Pagination / filters | Key fields |
|---|---|---|---|
| `GET /v3/ledger/` | `funding`, `withdrawal`, `trade`, `fee` | `limit` ≤ 100 (25), `marker=eid`, `sort` | `eid`, `operation`, `created_at`, `balance_updates[{currency,amount}]`, `details{tid,oid,fid,wid,method}` |
| `GET /v3/user_trades/` | Executed trades | `limit` ≤ 100, `marker`, `sort`, `book`, `tid` | `tid`, `oid`, `book`, currencies, `price`, `side`, `fees_amount`, `fees_currency`, `created_at` |
| `GET /v3/fundings/` | Deposits | `limit` ≤ 100, `marker`, `status`, `method`, `fids` | `fid`, `status`, `amount`, `currency`, `asset`, `method`, `details` (sender CLABE), `legal_operation_entity` |
| `GET /v3/withdrawals/` | Withdrawals | `limit` ≤ 100, `marker`, `status`, `method`, `currency`, `wids`, `origin_ids` | `wid`, `status`, `amount` (incl. fee), `currency`, `method`, `details` (address, tx hash, fee, amount_to_send) |
| `GET /v3/balance/` | Balances | None | `currency`, `total`, `locked`, `available` |
| `GET /v3/fees` | Fee schedule | None | `fees[]`, `deposit_fees[]`, `withdrawal_fees{}` |
| `GET /api/v4/currency_conversions/{id}` | One conversion | By `id`/`oid` | `from_amount/currency`, `to_amount/currency`, `rate`, `status` |

```http
GET /v3/ledger/?limit=100&sort=desc
Authorization: Bitso <key>:<nonce>:<signature>
```

```json
{"success":true,"payload":[{
  "eid":"c4ca4238a0b923820dcc509a6f75849b","operation":"trade",
  "created_at":"2016-04-08T17:52:31.000+00:00",
  "balance_updates":[{"currency":"btc","amount":"-0.25232073"},
                     {"currency":"mxn","amount":"1013.540958479115"}],
  "details":{"tid":51756,"oid":"wri0yg8miihs80ngk"}
}]}
```

Withdrawals use the same shape:

```http
GET /v3/withdrawals/?limit=100&status=complete
```

```json
{"wid":"cc32...","status":"complete","currency":"usdt","amount":"35.16",
 "details":{"fee":"5.16","amount_to_send":"30.00"}}
```

## 4. Sandbox, rate limits and errors

- **Stage/sandbox:** separate accounts and keys from production. Web:
  `https://stage.bitso.com`; REST: `https://api-sandbox.bitso.com/api/v3/`
  ([general](https://docs.bitso.com/bitso-api/docs/general-concepts)). Testing
  phone verification requires emailing `developers@bitso.com`; test funds are
  documented as Bitcoin testnet and Ethereum Ropsten (verify current support).
- **Rate limits:** public **60 RPM per IP**; private **300 RPM per verified
  account**. Exceeding a limit locks out for one minute; repeated lockouts can
  become 24 hours. Limits are per account, so keys likely share the 300 RPM
  (inferred). Cache public data.
- **Errors:** `{"success":false,"error":{"code","message"}}`. Key codes: `0202`
  key not authorized; `0213` IP not allowed; `0215` bad signature; `0206/0207`
  bad nonce; `0801` rate limit; `0802` too many attempts (HTTP 420). Retry
  `0801/0802/5xx` with backoff; fix `0202/0213/0215` before retrying.

## 5. Nvio findings

- **What it is:** Nvio Pagos México, S.A.P.I. de C.V. is an IFPE authorised by
  Mexico’s CNBV (licence P022/2020, 22 Jan 2020). It is the payments entity
  behind Bitso’s MXN rail, providing the user’s CLABE and SPEI transfers
  ([support](https://support.bitso.com/hc/en-us/articles/9217731460884-What-is-Nvio-Pagos-Mexico)).
- **Same login/account:** `nvio.mx` uses the same email/password as Bitso and
  shows the MXN wallet ([support](https://support.bitso.com/hc/en-us/articles/9217559680276-How-do-I-access-my-Nvio-account)).
  Bitso docs call Nvio the entity operating MXN deposits/withdrawals; payloads
  can carry `legal_operation_entity: "Nvio Pagos Mexico"` ([fundings](https://docs.bitso.com/bitso-payouts-funding/docs/fundings)).
- **No separate personal API:** the Nvio/Bitso Business API (CLABEs, pay-ins,
  payouts, account validation) is B2B with separate onboarding/KYB
  ([Bitso Business](https://business.bitso.com/spei-payments)). A personal
  Bitso key should see Nvio MXN movements as ordinary fundings/withdrawals.
- **Spendly treatment:** one custodian, **Bitso**, with the MXN CLABE stored as
  account metadata (label “Bitso (Nvio)” in the UI if desired). Do not create a
  second custodian or transfer rows between “Bitso” and “Nvio”. A standalone
  Nvio-only account has no documented read API; use manual/CSV.

## 6. Data mapping

| Bitso event | Spendly record | Rule |
|---|---|---|
| Funding fiat/crypto | `transactions` | Own CLABE/address → `transfer`; third party → `income`/`adjustment`. |
| Withdrawal | `transactions` | Own bank/wallet → `transfer`; third party → `expense`. Match CLABE/`withdrawal_address`. |
| Trade with fiat (MXN/USD) | `investment_ops` | Crypto bought → `buy`; sold → `sell`; `fiat_amount` = fiat leg. |
| Trade crypto ↔ crypto | `investment_ops`, `conversion_out` + `conversion_in` | Two rows, shared `conversion_id`, positive quantities, no contribution. |
| Ledger `fee` tied by `tid` | `investment_ops.fee_usd` | Do not create a second expense for trade fees. |
| Withdrawal fee | `transactions`, `expense` (category `fees`) | Transfer at `amount_to_send`, book the fee separately; use one rule globally. |
| Bitso conversion (v4) | `conversion_out` + `conversion_in` | Group by the v4 conversion id when known; else one crypto-crypto trade = one pair. |
| Yield/staking | `investment_ops`, `yield` (asset) or `income` (MXN) | Ledger documents four operation types; Earn likely arrives as `funding`. Verify. |
| Pending/failed movement | `transactions`, `pending` or ignored | Only `complete` becomes `confirmed`; reconcile failed withdrawals with refunds. |

**External IDs** (unique on `(owner_id, source, external_id)`):
`bitso:prod:ledger:<eid>`, `bitso:prod:trade:<tid>`,
`bitso:prod:funding:<fid>`, `bitso:prod:withdrawal:<wid>`,
`bitso:prod:conversion:<oid>`. Use ledger IDs when present; funding/withdrawal
IDs are fallbacks, never both. If `eid` is missing, hash
`operation + created_at + details.tid/fid/wid + balance_updates`; keep raw IDs
in the audit payload. Both `transactions.external_id` and
`investment_ops.external_id` exist and are required for non-manual rows.

**Date/time:** parse ISO 8601 with offset to UTC; convert to
`America/Mexico_City` for the user-facing `date`; keep UTC for ordering and
watermarks. Do not dedup on local date. **Amounts:** use `rust_decimal`, never
`f64`; normalise tickers to `assets`. For crypto/MXN, `fiat_amount` is the MXN
leg; for crypto/USD, convert at the trade timestamp and mark it estimated.
`price_usd` comes from the USD book or MXN and the MXN/USD rate. Treat USDC/USDT
as crypto assets, not as accounting 1.00.

**Internal transfers:** keep a per-user registry of own CLABEs, crypto addresses
and Bitso account IDs. Match before classifying; collapse the two legs of a
bank↔Bitso movement into one `transfer`. Never infer “own account” from
amount/date alone. The ledger is canonical; details only enrich it. Never import
a trade from both ledger and `/user_trades/`. Withdrawals are movements, not
sales.

## 7. Sync strategy

1. **Backfill:** default 24 months, configurable to all history. No date filter:
   request `limit=100&sort=desc`, page by `marker=eid` until `created_at` is
   older than the cutoff. Store `last_eid` and `last_created_at` in
   `sync_sources` (extend its current shape with cursor fields).
2. **Incremental:** every 15–30 minutes, fetch newest pages until the stored
   `eid` or `watermark - 7 days`. The overlap catches late entries; upsert by
   `(owner_id, source, external_id)` and update only mutable fields.
3. **Enrich and reconcile:** fetch trade/funding/withdrawal/conversion details
   when permitted; refresh pending withdrawals and fundings. Ignore failed
   withdrawals and link refund fundings to the failed `wid`.
4. **Budget and audit:** enforce ~2 req/s per user, backoff on HTTP 420, stop on
   `0202/0213`; log `sync_runs` counts, errors and cursor. Keep runs idempotent
   and resumable.

Webhooks are optional; they need a public callback and still require GET
reconciliation. Polling is the simpler V2 default.

## 8. Fixed outbound IP

Bitso’s allowlist accepts up to five exact addresses; sync traffic must egress
from one of them.

| Option | How | Trade-off |
|---|---|---|
| **Elastic IP on EC2** (recommended) | Public subnet + internet gateway; EIP on the primary ENI | Static and cheapest; EIP is charged whether attached or idle; re-associate on instance replacement ([AWS](https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/elastic-ip-addresses-eip.html)). |
| EIP on NAT Gateway | Private subnet; NAT holds the EIP | More isolation, extra hourly/data cost; overkill for one EC2. |
| Egress proxy with EIP | App uses `HTTPS_PROXY` | Useful if the app cannot own an EIP; extra failure point. |

Dynamic IP/VPN/Cloudflare are not viable: the allowlist is exact; Cloudflare
affects inbound only. Move the EIP if the instance is rebuilt. If multiple
instances are added, use one egress or allowlist every IP
(max five). The allowlist appears to take individual IPv4 addresses, not CIDRs;
IPv6 is unverified. Verify egress before saving it in Bitso.

## 9. Rust client

`bitsors` v1.1.16 (January 2023) is not suitable: its repository returns 404,
it has no release since 2023 ([crates.io](https://crates.io/crates/bitsors)),
it signs Nonce v1 (`as_millis()`, 13 digits, no salt) and so fails current
validation, and its `marker` is `u32` while ledger markers are string `eid`s
([source](https://docs.rs/crate/bitsors/latest/source/src/client.rs)). It also
uses OpenSSL and lacks conversions/modern payout details.

Use a small internal client: `reqwest` (rustls), `hmac`, `sha2`, `hex`,
`chrono`, `serde`, `rust_decimal`, `secrecy`/`zeroize`, and redacted `tracing`.
Implement only the read endpoints; sign the exact path/query; generate Nonce v2;
deserialise decimal strings; retry only throttling/5xx. Unit-test the signature
against the documented shell example and test JSON fixtures. This is ~300–500
lines and avoids a dependency already broken by the 2025 nonce change.

## 10. Security, ToS and legal constraints

- Encrypt secrets at rest (KMS/envelope, not plaintext in
  `sync_sources.encrypted_config`), never return them, and redact keys, CLABEs,
  addresses and amounts from logs. Scope by `owner_id`; a `super_admin` must not
  read another user’s Bitso credentials.
- Enforce least privilege, IP allowlist, no withdrawals/security actions,
  rotation, and alerts on `0202`/`0213`. Separate keys per environment/purpose.
- Bitso’s ToS (last updated 2026-04-14) makes the account holder responsible for
  API keys and all account activity (§22.1), and allows changes
  ([ToS](https://bitso.com/legal/GI/terms)). Automated use through the official
  API is contemplated, but scraping, credential sharing without consent, and any
  write/withdrawal action are out of scope. If Spendly stores other users’ keys,
  obtain consent, document retention/deletion, and get legal review. Not legal
  advice.
- “Read-only” means Spendly never calls a state-changing endpoint; the key may
  still carry Place orders (§2).

## 11. Risks and open questions

| Risk / question | Why it matters | Next step |
|---|---|---|
| Does `/ledger/` work with only View balances + View account information? | Decides whether a true read-only key is possible | Throwaway stage key; record success/`0202` |
| Are `/fundings/` and `/withdrawals/` available to personal accounts? | Documented under the business API | Test in stage; fall back to ledger-only |
| Pending/failed items and refunds in the ledger | Risk of double counting | Compare ledger with failed withdrawals in stage |
| How are Earn/staking rewards represented? | Only four ledger operation types documented | Observe a reward cycle; map to `yield`/`income` |
| Multi-leg conversion grouping | One app conversion may create several trades | Group by conversion id when available; else flag pairs |
| IP format, shared limits, Nvio-only accounts, MCP connector | Deployment and edge cases | Confirm in UI/API; treat Nvio-only as manual/CSV; MCP is early access |

## 12. Recommended approach

1. In stage, create `spendly-read` (View balances + View account information,
   IP-restricted) and test `/balance/`, `/ledger/`, `/fundings/`,
   `/withdrawals/`, `/fees`. Add Place orders to a second key only if needed.
2. Allocate and associate an Elastic IP; allowlist it in both keys; record it in
   the runbook.
3. Implement the HMAC client with Nonce v2 and the read endpoints.
4. Backfill 24 months of ledger entries; store cursors; sync every 15–30 minutes
   with a 7-day overlap; map events using §6 and dedup on external IDs.
5. Keep one Bitso/Nvio custodian, add an own-account registry, log `sync_runs`,
   alert on permission/IP/signature failures, and re-test permissions before
   enabling real users.

## Sources

All accessed 2026-12-05.

- [Generate API credentials](https://docs.bitso.com/bitso-api/docs/2-generate-your-api-credentials) · [Create signed requests](https://docs.bitso.com/bitso-api/docs/create-signed-requests) · [Nonce v2](https://docs.bitso.com/bitso-api/docs/nonce-v2-rollout)
- [General concepts, rate limits, sandbox](https://docs.bitso.com/bitso-api/docs/general-concepts) · [List ledger](https://docs.bitso.com/bitso-api/docs/list-ledger) · [List user trades](https://docs.bitso.com/bitso-api/docs/user-trades)
- [Get account balance](https://docs.bitso.com/bitso-api/docs/get-account-balance) · [List fees](https://docs.bitso.com/bitso-api/docs/list-fees) · [Understanding conversions](https://docs.bitso.com/bitso-api/docs/understanding-conversions) · [Conversion status](https://docs.bitso.com/bitso-api/docs/get-a-conversion-status)
- [Listing fundings](https://docs.bitso.com/bitso-payouts-funding/docs/fundings) · [Listing withdrawals](https://docs.bitso.com/bitso-payouts-funding/docs/list-your-withdrawals)
- [Auth errors](https://docs.bitso.com/bitso-api/docs/authentication-error-02-http-401) · [Throttling errors](https://docs.bitso.com/bitso-api/docs/throttling-errors-08-http-420)
- [Bitso support — API keys](https://support.bitso.com/hc/en-us/articles/4415097148948-How-do-I-set-up-my-API-keys) · [What is Nvio](https://support.bitso.com/hc/en-us/articles/9217731460884-What-is-Nvio-Pagos-Mexico) · [Access Nvio](https://support.bitso.com/hc/en-us/articles/9217559680276-How-do-I-access-my-Nvio-account)
- [Bitso ToS](https://bitso.com/legal/GI/terms) · [Bitso Business SPEI/Nvio](https://business.bitso.com/spei-payments) · [AWS Elastic IP](https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/elastic-ip-addresses-eip.html)
- [crates.io — bitsors](https://crates.io/crates/bitsors) · [docs.rs — bitsors source](https://docs.rs/crate/bitsors/latest/source/src/client.rs)
