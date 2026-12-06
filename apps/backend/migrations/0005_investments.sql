-- Investments (m1.4): owner scoping, transfer/conversion/fee/note fields, and
-- balance snapshots. See docs/develop/project/plans/04-investments.md.
--
-- SAFETY: `investment_ops` already exists in 0001_init without `owner_id`.
-- This migration adds `owner_id NOT NULL` with no backfill possible (there is
-- no owner to infer for legacy rows). Production has no investment data yet;
-- on a local database with rows, empty `investment_ops` before applying:
--
--   truncate table investment_ops;
--
-- `balance_snapshots` is created here for the ERD (m1.4), but its HTTP CRUD is
-- intentionally deferred to m2.6 reconciliation.

-- MySQL 8.4 refuses a CHECK constraint on a column whose foreign key uses
-- `ON DELETE SET NULL` (error 3823). The original 0001 FK is SET NULL, but the
-- transfer invariant needs to compare `custodian_id` and `custodian_to_id`.
-- Re-create both custodian FKs as RESTRICT: the catalogs API already refuses to
-- delete an in-use custodian, so the observable behaviour is the same while the
-- database can enforce the locked transfer CHECK. This is a deliberate,
-- documented deviation from the plan's `custodian_to_id ... ON DELETE SET NULL`
-- (MySQL 8.4 forbids CHECK constraints on a SET NULL foreign-key column).
alter table investment_ops
    drop foreign key investment_ops_custodian_fk;

alter table investment_ops
    add constraint investment_ops_custodian_fk
        foreign key (custodian_id) references custodians (id) on delete restrict;

alter table investment_ops
    add column owner_id        binary(16) not null,
    add column custodian_to_id binary(16) null,
    add column deleted_at      timestamp null,
    add column fiat_currency   char(3) not null default 'MXN',
    add column conversion_id   binary(16) null,
    drop index investment_ops_source_external_uq,
    drop check investment_ops_type_check,
    add constraint investment_ops_type_check check (type in
        ('buy', 'sell', 'transfer', 'bonus', 'yield', 'adjustment',
         'conversion_in', 'conversion_out')),
    add constraint investment_ops_owner_fk
        foreign key (owner_id) references users (id) on delete cascade,
    add constraint investment_ops_custodian_to_fk
        foreign key (custodian_to_id) references custodians (id) on delete restrict,
    add constraint investment_ops_owner_source_external_uq
        unique (owner_id, source, external_id),
    add index investment_ops_owner_date_idx (owner_id, date, created_at),
    add index investment_ops_owner_asset_date_idx (owner_id, asset_id, date),
    add index investment_ops_owner_custodian_date_idx (owner_id, custodian_id, date),
    add index investment_ops_owner_custodian_to_date_idx (owner_id, custodian_to_id, date),
    add index investment_ops_owner_deleted_date_idx (owner_id, deleted_at, date),
    add index investment_ops_owner_conversion_idx (owner_id, conversion_id),
    add constraint investment_ops_quantity_check check (
        (type = 'adjustment' and quantity <> 0)
        or (type <> 'adjustment' and quantity > 0)
    ),
    add constraint investment_ops_fee_check check (fee_usd >= 0),
    add constraint investment_ops_transfer_check check (
        (type = 'transfer' and custodian_id is not null and custodian_to_id is not null
            and custodian_id <> custodian_to_id)
        or (type <> 'transfer' and custodian_to_id is null)
    );

create table balance_snapshots (
    id           binary(16) primary key,
    owner_id     binary(16) not null,
    date         date not null,
    custodian_id binary(16) not null,
    asset_id     binary(16) not null,
    quantity     decimal(24, 8) not null,
    source       varchar(20) not null,
    created_at   timestamp not null default current_timestamp,
    constraint balance_snapshots_source_check check (source in ('api', 'manual')),
    constraint balance_snapshots_quantity_check check (quantity >= 0),
    constraint balance_snapshots_owner_fk
        foreign key (owner_id) references users (id) on delete cascade,
    constraint balance_snapshots_custodian_fk
        foreign key (custodian_id) references custodians (id) on delete restrict,
    constraint balance_snapshots_asset_fk
        foreign key (asset_id) references assets (id) on delete restrict,
    constraint balance_snapshots_uq
        unique (owner_id, date, custodian_id, asset_id, source),
    index balance_snapshots_owner_date_idx (owner_id, date)
) engine = InnoDB default charset = utf8mb4 collate = utf8mb4_0900_ai_ci;
