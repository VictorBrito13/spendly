-- Core schema for Spendly. Amounts use NUMERIC (exact decimals); never floats.

create table custodians (
    id         uuid primary key default gen_random_uuid(),
    name       text not null unique,
    type       text not null check (type in ('bank', 'exchange', 'wallet', 'cash')),
    active     boolean not null default true,
    created_at timestamptz not null default now()
);

create table assets (
    id         uuid primary key default gen_random_uuid(),
    symbol     text not null unique,
    type       text not null check (type in ('fiat', 'stablecoin', 'crypto', 'gold')),
    decimals   integer not null default 2,
    created_at timestamptz not null default now()
);

create table categories (
    id                       uuid primary key default gen_random_uuid(),
    name                     text not null unique,
    counts_as_real_spending  boolean not null default true,
    created_at               timestamptz not null default now()
);

create table transactions (
    id           uuid primary key default gen_random_uuid(),
    date         date not null,
    type         text not null check (type in ('income', 'expense', 'transfer')),
    amount       numeric(24, 8) not null,
    currency     text not null default 'MXN',
    category_id  uuid references categories (id) on delete set null,
    note         text,
    custodian_id uuid references custodians (id) on delete set null,
    source       text not null default 'manual'
                 check (source in ('manual', 'mercadopago', 'bitso', 'onchain', 'import')),
    external_id  text,
    status       text not null default 'confirmed'
                 check (status in ('pending', 'confirmed')),
    created_at   timestamptz not null default now(),
    updated_at   timestamptz not null default now(),
    unique (source, external_id)
);

create index transactions_date_idx on transactions (date);
create index transactions_category_idx on transactions (category_id);

create table investment_ops (
    id           uuid primary key default gen_random_uuid(),
    date         date not null,
    asset_id     uuid not null references assets (id),
    type         text not null check (type in ('buy', 'sell', 'transfer')),
    quantity     numeric(24, 8) not null,
    fiat_amount  numeric(24, 8),
    price_usd    numeric(24, 8),
    fee_usd      numeric(24, 8) not null default 0,
    custodian_id uuid references custodians (id) on delete set null,
    note         text,
    source       text not null default 'manual',
    external_id  text,
    created_at   timestamptz not null default now(),
    unique (source, external_id)
);

create index investment_ops_asset_idx on investment_ops (asset_id);

create table price_snapshots (
    id         uuid primary key default gen_random_uuid(),
    date       date not null,
    asset_id   uuid not null references assets (id),
    price_usd  numeric(24, 8) not null,
    price_mxn  numeric(24, 8),
    provider   text not null,
    created_at timestamptz not null default now(),
    unique (date, asset_id, provider)
);
