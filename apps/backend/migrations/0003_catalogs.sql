-- Catalogs (m1.2): timestamps, asset class/kind taxonomy, and default seeds.
-- Global catalogs: no owner_id. See docs/develop/project/plans/02-catalogs.md.

alter table categories
    add column updated_at timestamp not null default current_timestamp on update current_timestamp after created_at;

alter table custodians
    add column updated_at timestamp not null default current_timestamp on update current_timestamp after created_at;

alter table assets
    add column updated_at timestamp not null default current_timestamp on update current_timestamp after created_at;

alter table assets drop check assets_type_check;

alter table assets change column type class varchar(20) not null;

alter table assets add column kind varchar(20) null after class;

update assets set class = 'crypto', kind = 'stablecoin' where class = 'stablecoin';
update assets set class = 'commodity', kind = 'metal' where class = 'gold';

alter table assets
    add constraint assets_class_check check (class in ('fiat', 'crypto', 'commodity', 'security'));

alter table assets
    add constraint assets_kind_check check (
        (class = 'fiat' and kind is null)
        or (class = 'crypto' and kind in ('coin', 'stablecoin'))
        or (class = 'commodity' and kind = 'metal')
        or (class = 'security' and kind in ('stock', 'etf', 'bond'))
    );

alter table assets
    add constraint assets_decimals_check check (decimals between 0 and 8);

insert ignore into categories (id, name, counts_as_real_spending) values
    (uuid_to_bin('c0000000-0000-4000-8000-000000000001'), 'Necesario', 1),
    (uuid_to_bin('c0000000-0000-4000-8000-000000000002'), 'Opcional', 1),
    (uuid_to_bin('c0000000-0000-4000-8000-000000000003'), 'Extraordinario', 1),
    (uuid_to_bin('c0000000-0000-4000-8000-000000000004'), 'Cultura', 1);

insert ignore into custodians (id, name, type, active) values
    (uuid_to_bin('d0000000-0000-4000-8000-000000000001'), 'Revolut', 'bank', 1),
    (uuid_to_bin('d0000000-0000-4000-8000-000000000002'), 'Mercado Pago', 'wallet', 1),
    (uuid_to_bin('d0000000-0000-4000-8000-000000000003'), 'Bitso', 'exchange', 1),
    (uuid_to_bin('d0000000-0000-4000-8000-000000000004'), 'Tangem', 'wallet', 1),
    (uuid_to_bin('d0000000-0000-4000-8000-000000000005'), 'MEXC', 'exchange', 1),
    (uuid_to_bin('d0000000-0000-4000-8000-000000000006'), 'Phantom', 'wallet', 1);

insert ignore into assets (id, symbol, class, kind, decimals) values
    (uuid_to_bin('a0000000-0000-4000-8000-000000000001'), 'MXN', 'fiat', null, 2),
    (uuid_to_bin('a0000000-0000-4000-8000-000000000002'), 'USD', 'fiat', null, 2),
    (uuid_to_bin('a0000000-0000-4000-8000-000000000003'), 'BTC', 'crypto', 'coin', 8),
    (uuid_to_bin('a0000000-0000-4000-8000-000000000004'), 'ETH', 'crypto', 'coin', 8),
    (uuid_to_bin('a0000000-0000-4000-8000-000000000005'), 'TRX', 'crypto', 'coin', 8),
    (uuid_to_bin('a0000000-0000-4000-8000-000000000006'), 'XLM', 'crypto', 'coin', 8),
    (uuid_to_bin('a0000000-0000-4000-8000-000000000007'), 'LINK', 'crypto', 'coin', 8),
    (uuid_to_bin('a0000000-0000-4000-8000-000000000008'), 'USDC', 'crypto', 'stablecoin', 8),
    (uuid_to_bin('a0000000-0000-4000-8000-000000000009'), 'USDT', 'crypto', 'stablecoin', 8),
    (uuid_to_bin('a0000000-0000-4000-8000-00000000000a'), 'PAXG', 'commodity', 'metal', 8),
    (uuid_to_bin('a0000000-0000-4000-8000-00000000000b'), 'XAUT', 'commodity', 'metal', 8);
