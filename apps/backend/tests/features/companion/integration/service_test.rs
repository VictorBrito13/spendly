use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, TimeZone, Utc};
use sqlx::MySqlPool;
use uuid::Uuid;

use spendly_backend::features::companion::CompanionService;
use spendly_backend::features::companion::adapters::chat::DisabledChatProvider;
use spendly_backend::features::companion::adapters::persistence::{
    MySqlConversationRepository, MySqlMessageRepository,
};
use spendly_backend::features::companion::application::ports::{
    AuditEvent, AuditSink, ChatProvider, ChatReply, ChatRequest, Clock, GoalContext,
    PlanningContext, PlanningContextReader, RawProposal,
};
use spendly_backend::features::companion::domain::CompanionError;
use spendly_backend::shared::domain::money::{Currency, Money};
use spendly_backend::shared::rate_limit::RateLimiter;

struct FixedClock(DateTime<Utc>);

impl Clock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        self.0
    }
}

struct NoopAudit;

impl AuditSink for NoopAudit {
    fn record(&self, _event: AuditEvent) {}
}

struct FakeChat {
    reply: ChatReply,
}

#[async_trait]
impl ChatProvider for FakeChat {
    fn model(&self) -> &str {
        "fake-model"
    }

    async fn complete(&self, _request: ChatRequest) -> Result<ChatReply, CompanionError> {
        Ok(self.reply.clone())
    }
}

struct FakeContext(Vec<GoalContext>);

#[async_trait]
impl PlanningContextReader for FakeContext {
    async fn context(
        &self,
        _owner_id: Uuid,
        now: DateTime<Utc>,
    ) -> Result<PlanningContext, CompanionError> {
        Ok(PlanningContext {
            goals: self.0.clone(),
            month_label: now.format("%Y-%m").to_string(),
            month_surplus: Some(Money::new(
                rust_decimal::Decimal::from_str_exact("3000.00").unwrap(),
                Currency::Mxn,
            )),
        })
    }
}

fn fixed_clock() -> FixedClock {
    FixedClock(Utc.with_ymd_and_hms(2026, 12, 7, 12, 0, 0).unwrap())
}

fn build_service(
    pool: MySqlPool,
    reply: ChatReply,
    context: Vec<GoalContext>,
    rate_limit: u32,
) -> Arc<CompanionService> {
    Arc::new(CompanionService::new(
        Arc::new(FakeChat { reply }),
        Arc::new(MySqlConversationRepository::new(pool.clone())),
        Arc::new(MySqlMessageRepository::new(pool)),
        Arc::new(FakeContext(context)),
        Arc::new(fixed_clock()),
        Arc::new(NoopAudit),
        Arc::new(RateLimiter::new(rate_limit, Duration::from_secs(3_600))),
        20,
        2000,
    ))
}

async fn create_user(pool: &MySqlPool, email: &str) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO users (id, email, password_hash) VALUES (?, ?, 'test-hash')")
        .bind(id)
        .bind(email)
        .execute(pool)
        .await
        .unwrap();
    id
}

fn goal_proposal() -> RawProposal {
    RawProposal {
        kind: Some("goal".to_string()),
        name: Some("Viaje a Oaxaca".to_string()),
        target_amount: Some("12000.00".to_string()),
        target_date: Some("2027-04-01".to_string()),
        ..Default::default()
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn given_a_goal_proposal_when_sent_then_messages_persist_and_proposal_validates(
    pool: MySqlPool,
) {
    let service = build_service(
        pool.clone(),
        ChatReply {
            content: "Claro, te propongo esta meta.".to_string(),
            proposals: vec![goal_proposal()],
        },
        Vec::new(),
        100,
    );
    let owner = create_user(&pool, "owner@example.com").await;
    let conversation = service.create_conversation(owner, None).await.unwrap();

    let sent = service
        .send(
            owner,
            conversation.id,
            "Quiero ahorrar para un viaje a Oaxaca".to_string(),
        )
        .await
        .unwrap();

    assert_eq!(sent.proposals.len(), 1);
    assert!(sent.warnings.is_empty());
    assert_eq!(sent.message.content, "Claro, te propongo esta meta.");

    let messages = service.messages(owner, conversation.id).await.unwrap();
    assert_eq!(messages.len(), 2);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_an_invalid_proposal_when_sent_then_dropped_with_warning(pool: MySqlPool) {
    let mut invalid = goal_proposal();
    invalid.target_amount = Some("0".to_string());
    let service = build_service(
        pool.clone(),
        ChatReply {
            content: "Ok".to_string(),
            proposals: vec![invalid],
        },
        Vec::new(),
        100,
    );
    let owner = create_user(&pool, "owner@example.com").await;
    let conversation = service.create_conversation(owner, None).await.unwrap();

    let sent = service
        .send(owner, conversation.id, "Quiero una meta".to_string())
        .await
        .unwrap();

    assert!(sent.proposals.is_empty());
    assert_eq!(sent.warnings.len(), 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_a_contribution_for_unknown_goal_when_sent_then_dropped(pool: MySqlPool) {
    let service = build_service(
        pool.clone(),
        ChatReply {
            content: "Ok".to_string(),
            proposals: vec![RawProposal {
                kind: Some("contribution".to_string()),
                goal_id: Some(Uuid::new_v4().to_string()),
                amount: Some("500.00".to_string()),
                date: Some("2026-12-06".to_string()),
                ..Default::default()
            }],
        },
        Vec::new(),
        100,
    );
    let owner = create_user(&pool, "owner@example.com").await;
    let conversation = service.create_conversation(owner, None).await.unwrap();

    let sent = service
        .send(owner, conversation.id, "Aboné 500".to_string())
        .await
        .unwrap();

    assert!(sent.proposals.is_empty());
    assert_eq!(sent.warnings.len(), 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_owner_a_conversation_when_owner_b_sends_then_not_found(pool: MySqlPool) {
    let service = build_service(
        pool.clone(),
        ChatReply {
            content: "Ok".to_string(),
            proposals: Vec::new(),
        },
        Vec::new(),
        100,
    );
    let owner_a = create_user(&pool, "a@example.com").await;
    let owner_b = create_user(&pool, "b@example.com").await;
    let conversation = service.create_conversation(owner_a, None).await.unwrap();

    assert!(matches!(
        service
            .send(owner_b, conversation.id, "hola".to_string())
            .await,
        Err(CompanionError::NotFound)
    ));
    assert!(
        service
            .list_conversations(owner_b)
            .await
            .unwrap()
            .is_empty()
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn given_rate_budget_exhausted_when_sending_then_rate_limited(pool: MySqlPool) {
    let service = build_service(
        pool.clone(),
        ChatReply {
            content: "Ok".to_string(),
            proposals: Vec::new(),
        },
        Vec::new(),
        1,
    );
    let owner = create_user(&pool, "owner@example.com").await;
    let conversation = service.create_conversation(owner, None).await.unwrap();

    service
        .send(owner, conversation.id, "hola".to_string())
        .await
        .unwrap();
    let second = service
        .send(owner, conversation.id, "otra".to_string())
        .await;
    assert!(matches!(second, Err(CompanionError::RateLimited)));
}

#[sqlx::test(migrations = "./migrations")]
async fn given_disabled_provider_when_sending_then_unavailable(pool: MySqlPool) {
    let service = Arc::new(CompanionService::new(
        Arc::new(DisabledChatProvider),
        Arc::new(MySqlConversationRepository::new(pool.clone())),
        Arc::new(MySqlMessageRepository::new(pool.clone())),
        Arc::new(FakeContext(Vec::new())),
        Arc::new(fixed_clock()),
        Arc::new(NoopAudit),
        Arc::new(RateLimiter::new(100, Duration::from_secs(3_600))),
        20,
        2000,
    ));
    let owner = create_user(&pool, "owner@example.com").await;
    let conversation = service.create_conversation(owner, None).await.unwrap();

    assert!(matches!(
        service
            .send(owner, conversation.id, "hola".to_string())
            .await,
        Err(CompanionError::Unavailable)
    ));
}
