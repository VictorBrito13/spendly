-- Imports (m1.7): persisted preview batches, parsed rows and the bounded staged
-- cell grid used for mapping corrections. Raw upload bytes are never stored.
-- See docs/develop/project/plans/07-imports.md.

create table import_batches (
    id             binary(16) primary key,
    owner_id       binary(16) not null,
    filename       varchar(255) not null,
    source_kind    varchar(32) not null,
    dataset_kind   varchar(20) not null,
    file_hash      char(64) not null,
    header_row     int not null default 1,
    header_mapping json not null,
    mapping_source varchar(20) not null default 'deterministic',
    status         varchar(20) not null default 'pending_review',
    total_rows     int not null default 0,
    imported_rows  int not null default 0,
    duplicate_rows int not null default 0,
    rejected_rows  int not null default 0,
    created_at     timestamp not null default current_timestamp,
    updated_at     timestamp not null default current_timestamp on update current_timestamp,
    confirmed_at   timestamp null,
    constraint import_batches_source_check
        check (source_kind in ('sheets_export', 'source_csv')),
    constraint import_batches_dataset_check
        check (dataset_kind in ('transactions', 'investments')),
    constraint import_batches_status_check
        check (status in ('pending_review', 'confirmed', 'cancelled', 'failed')),
    constraint import_batches_mapping_source_check
        check (mapping_source in ('deterministic', 'ai', 'manual', 'hybrid')),
    constraint import_batches_counts_check
        check (total_rows >= 0 and imported_rows >= 0
               and duplicate_rows >= 0 and rejected_rows >= 0),
    constraint import_batches_owner_fk
        foreign key (owner_id) references users (id) on delete cascade,
    index import_batches_owner_created_idx (owner_id, created_at, id),
    index import_batches_owner_status_idx (owner_id, status),
    index import_batches_owner_file_idx (owner_id, file_hash)
) engine = InnoDB default charset = utf8mb4 collate = utf8mb4_0900_ai_ci;

create table import_rows (
    id                        binary(16) primary key,
    owner_id                  binary(16) not null,
    batch_id                  binary(16) not null,
    `row_number`              int not null,
    kind                      varchar(20) not null,
    external_id               varchar(255) not null,
    payload                   json not null,
    validation_status         varchar(20) not null default 'new',
    include_row               tinyint(1) not null default 1,
    category_id               binary(16) null,
    error_code                varchar(64) null,
    error_detail              varchar(500) null,
    target_transaction_id     binary(16) null,
    target_investment_op_id   binary(16) null,
    created_at                timestamp not null default current_timestamp,
    updated_at                timestamp not null default current_timestamp on update current_timestamp,
    constraint import_rows_kind_check
        check (kind in ('transaction', 'investment')),
    constraint import_rows_status_check
        check (validation_status in
               ('new', 'duplicate', 'invalid', 'imported', 'rejected', 'skipped')),
    -- MySQL 8.4 forbids a CHECK on columns participating in a SET NULL foreign
    -- key (error 3823). The "only one target id" invariant is enforced by the
    -- application instead of the database; both FKs keep ON DELETE SET NULL.
    constraint import_rows_owner_fk
        foreign key (owner_id) references users (id) on delete cascade,
    constraint import_rows_batch_fk
        foreign key (batch_id) references import_batches (id) on delete cascade,
    constraint import_rows_category_fk
        foreign key (category_id) references categories (id) on delete set null,
    constraint import_rows_transaction_fk
        foreign key (target_transaction_id) references transactions (id) on delete set null,
    constraint import_rows_investment_fk
        foreign key (target_investment_op_id) references investment_ops (id) on delete set null,
    constraint import_rows_batch_row_uq unique (batch_id, `row_number`),
    constraint import_rows_batch_external_uq unique (batch_id, external_id),
    index import_rows_owner_batch_status_idx (owner_id, batch_id, validation_status),
    index import_rows_owner_external_idx (owner_id, external_id)
) engine = InnoDB default charset = utf8mb4 collate = utf8mb4_0900_ai_ci;

-- Bounded staging of the parsed cell grid (header row included) so a mapping
-- correction can re-extract values without re-uploading. Cleared on
-- confirm/cancel; raw file bytes are never stored.
create table import_cells (
    batch_id   binary(16) not null,
    `row_number` int not null,
    owner_id   binary(16) not null,
    cells      json not null,
    constraint import_cells_pk primary key (batch_id, `row_number`),
    constraint import_cells_batch_fk
        foreign key (batch_id) references import_batches (id) on delete cascade,
    constraint import_cells_owner_fk
        foreign key (owner_id) references users (id) on delete cascade,
    index import_cells_owner_idx (owner_id)
) engine = InnoDB default charset = utf8mb4 collate = utf8mb4_0900_ai_ci;
