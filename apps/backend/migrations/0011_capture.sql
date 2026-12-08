-- Capture (V3): allow `source = 'capture'` on transactions and store metadata-only
-- extraction logs for the Topic-5 accuracy deliverable. Image bytes are never stored.

alter table transactions drop check transactions_source_check;
alter table transactions
    add constraint transactions_source_check
    check (source in ('manual', 'mercadopago', 'bitso', 'onchain', 'import', 'capture'));

create table capture_extractions (
    id             binary(16) primary key,
    owner_id       binary(16) not null,
    model          varchar(120) not null,
    elapsed_ms     int not null,
    image_bytes    int not null,
    mime           varchar(40) not null,
    drafts         json not null,
    accepted_count int not null default 0,
    committed_at   timestamp null,
    created_at     timestamp not null default current_timestamp,
    constraint capture_extractions_owner_fk foreign key (owner_id) references users (id) on delete cascade,
    index capture_extractions_owner_created_idx (owner_id, created_at)
) engine = InnoDB default charset = utf8mb4 collate = utf8mb4_0900_ai_ci;
