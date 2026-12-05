-- Transactions (m1.3): ownership, transfer target, soft delete, constraints and
-- owner-scoped indexes. See docs/develop/project/plans/03-transactions.md and
-- docs/develop/database/erd.md.
--
-- This is a pre-production delta on the table created by 0001_init. No production
-- data exists, so there is nothing to backfill: a pre-existing row has no correct
-- owner_id. Developers with local transaction rows must reset their dev database
-- (the migration is forward-only). This single file intentionally groups one
-- coordinated change to one table: identity, transfer model, soft delete, unique
-- key, indexes and CHECK constraints. It applies after 0003_catalogs.
--
-- MySQL 8.4 limitation (documented deviation): a CHECK constraint may not
-- reference a column that participates in a foreign key referential action
-- (CASCADE/SET NULL). The transfer rule must inspect category_id, custodian_id
-- and custodian_to_id, so those catalog FKs are re-created with ON DELETE
-- RESTRICT instead of ON DELETE SET NULL. The catalog use cases already refuse
-- to delete entries that are still referenced, and RESTRICT keeps the transfer
-- invariant enforceable by the database rather than silently nulling a side.
--
-- InnoDB still requires an index whose leftmost column is category_id for the
-- category FK; re-adding the FK makes MySQL recreate that index under the FK
-- name, in addition to the owner-scoped (owner_id, category_id) index.

alter table transactions
    add column owner_id binary(16) not null after id,
    add column custodian_to_id binary(16) null after custodian_id,
    add column deleted_at timestamp null after updated_at;

alter table transactions
    drop index transactions_source_external_uq,
    drop index transactions_date_idx,
    drop foreign key transactions_category_fk,
    drop foreign key transactions_custodian_fk,
    drop index transactions_category_idx;

alter table transactions
    add constraint transactions_owner_source_external_uq
        unique (owner_id, source, external_id),
    add index transactions_owner_date_idx (owner_id, date),
    add index transactions_owner_category_idx (owner_id, category_id),
    add index transactions_owner_source_idx (owner_id, source),
    add index transactions_owner_type_idx (owner_id, type),
    add index transactions_owner_deleted_date_idx (owner_id, deleted_at, date),
    add index transactions_custodian_to_idx (custodian_to_id);

alter table transactions
    add constraint transactions_owner_fk
        foreign key (owner_id) references users (id) on delete cascade,
    add constraint transactions_category_fk
        foreign key (category_id) references categories (id) on delete restrict,
    add constraint transactions_custodian_fk
        foreign key (custodian_id) references custodians (id) on delete restrict,
    add constraint transactions_custodian_to_fk
        foreign key (custodian_to_id) references custodians (id) on delete restrict;

alter table transactions
    add constraint transactions_amount_positive_check check (amount > 0),
    add constraint transactions_transfer_check check (
        (type = 'transfer' and custodian_id is not null and custodian_to_id is not null
            and custodian_id <> custodian_to_id and category_id is null)
        or (type <> 'transfer' and custodian_to_id is null)
    );
