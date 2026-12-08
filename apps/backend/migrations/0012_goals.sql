-- Savings goals (V3). Progress is tracked with explicit contributions rather than
-- transactions: allocating money to a goal usually keeps it in the same custodian.

create table goals (
    id            binary(16) primary key,
    owner_id      binary(16) not null,
    name          varchar(120) not null,
    target_amount decimal(24, 8) not null,
    target_date   date null,
    note          text null,
    status        varchar(20) not null default 'active',
    created_at    timestamp not null default current_timestamp,
    updated_at    timestamp not null default current_timestamp on update current_timestamp,
    deleted_at    timestamp null,
    constraint goals_status_check check (status in ('active', 'archived')),
    constraint goals_target_positive_check check (target_amount > 0),
    constraint goals_owner_fk foreign key (owner_id) references users (id) on delete cascade,
    index goals_owner_deleted_idx (owner_id, deleted_at, created_at)
) engine = InnoDB default charset = utf8mb4 collate = utf8mb4_0900_ai_ci;

create table goal_contributions (
    id         binary(16) primary key,
    owner_id   binary(16) not null,
    goal_id    binary(16) not null,
    amount     decimal(24, 8) not null,
    date       date not null,
    note       text null,
    created_at timestamp not null default current_timestamp,
    deleted_at timestamp null,
    constraint goal_contributions_amount_positive_check check (amount > 0),
    constraint goal_contributions_owner_fk foreign key (owner_id) references users (id) on delete cascade,
    constraint goal_contributions_goal_fk foreign key (goal_id) references goals (id) on delete cascade,
    index goal_contributions_owner_goal_idx (owner_id, goal_id, date)
) engine = InnoDB default charset = utf8mb4 collate = utf8mb4_0900_ai_ci;
