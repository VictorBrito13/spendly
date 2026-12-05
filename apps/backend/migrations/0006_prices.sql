-- Prices & FX (m1.5): finalize price_snapshots without recreating it.
-- The table already exists from 0001_init with the ERD columns and the
-- (date, asset_id, provider) unique key. No production data, no backfill.

alter table price_snapshots
    add constraint price_snapshots_price_usd_positive_check
        check (price_usd > 0),
    add constraint price_snapshots_price_mxn_positive_check
        check (price_mxn is null or price_mxn > 0),
    add constraint price_snapshots_provider_check
        check (provider in ('manual', 'cmc', 'coingecko', 'frankfurter')),
    add index price_snapshots_asset_date_idx (asset_id, date),
    add index price_snapshots_provider_date_idx (provider, date);
