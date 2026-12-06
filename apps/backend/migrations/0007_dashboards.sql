-- Dashboards (m1.6): one editable forecast-parameter row per owner.
-- See docs/develop/project/plans/06-dashboards.md and docs/develop/database/erd.md.
--
-- Dashboards own no raw financial data; this is the only table the module writes.
-- Amounts/rates are DECIMAL(24,8) (never floats); the CHECKs mirror the Rust
-- domain validation so a direct DB write cannot store an impossible parameter.

create table forecast_params (
    id                       binary(16) primary key,
    owner_id                 binary(16) not null,
    planned_monthly_savings  decimal(24, 8) not null default 0,
    conservative_haircut     decimal(24, 8) not null default 0.10000000,
    annual_change_volatiles  decimal(24, 8) not null default 0,
    annual_yield_stables     decimal(24, 8) not null default 0,
    created_at               timestamp not null default current_timestamp,
    updated_at               timestamp not null default current_timestamp
                             on update current_timestamp,
    constraint forecast_params_owner_uq unique (owner_id),
    constraint forecast_params_owner_fk
        foreign key (owner_id) references users (id) on delete cascade,
    constraint forecast_params_planned_check
        check (planned_monthly_savings >= 0),
    constraint forecast_params_haircut_check
        check (conservative_haircut >= 0 and conservative_haircut <= 1),
    constraint forecast_params_volatiles_check
        check (annual_change_volatiles >= -1 and annual_change_volatiles <= 1),
    constraint forecast_params_stables_check
        check (annual_yield_stables >= -1 and annual_yield_stables <= 1)
) engine = InnoDB default charset = utf8mb4 collate = utf8mb4_0900_ai_ci;
