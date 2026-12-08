-- Planning companion (V3). Conversations are owner-scoped and only store the text
-- plus validated goal/contribution proposals; no provider payloads or secrets.

create table planning_conversations (
    id         binary(16) primary key,
    owner_id   binary(16) not null,
    title      varchar(120) not null,
    created_at timestamp not null default current_timestamp,
    updated_at timestamp not null default current_timestamp on update current_timestamp,
    deleted_at timestamp null,
    constraint planning_conversations_owner_fk foreign key (owner_id) references users (id) on delete cascade,
    index planning_conversations_owner_updated_idx (owner_id, deleted_at, updated_at)
) engine = InnoDB default charset = utf8mb4 collate = utf8mb4_0900_ai_ci;

create table planning_messages (
    id              binary(16) primary key,
    owner_id        binary(16) not null,
    conversation_id binary(16) not null,
    role            varchar(20) not null,
    content         text not null,
    proposals       json null,
    created_at      timestamp not null default current_timestamp,
    constraint planning_messages_role_check check (role in ('user', 'assistant')),
    constraint planning_messages_owner_fk foreign key (owner_id) references users (id) on delete cascade,
    constraint planning_messages_conversation_fk foreign key (conversation_id) references planning_conversations (id) on delete cascade,
    index planning_messages_conversation_idx (conversation_id, created_at)
) engine = InnoDB default charset = utf8mb4 collate = utf8mb4_0900_ai_ci;
