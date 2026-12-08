use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;

use chrono::{DateTime, Days, NaiveDate, Utc};
use rust_decimal::Decimal;
use uuid::Uuid;

use super::ports::{
    AuditEvent, AuditSink, ChatProvider, ChatRequest, ChatTurn, Clock, ConversationRepository,
    MessageRepository, PlanningContext, PlanningContextReader, RawProposal,
};
use super::prompt::system_prompt;
use crate::features::companion::domain::{
    CompanionError, Conversation, MAX_TITLE_CHARS, Message, Proposal, Role, validate_user_content,
};
use crate::features::goals::domain::{normalize_name, normalize_note, validate_target};
use crate::shared::domain::money::{Currency, Money};
use crate::shared::rate_limit::RateLimiter;
use crate::shared::request_id;

#[derive(Debug, Clone)]
pub struct ConversationSummary {
    pub conversation: Conversation,
    pub message_count: i64,
}

#[derive(Debug, Clone)]
pub struct SentMessage {
    pub message: Message,
    pub proposals: Vec<Proposal>,
    pub warnings: Vec<String>,
}

pub struct CompanionService {
    provider: Arc<dyn ChatProvider>,
    conversations: Arc<dyn ConversationRepository>,
    messages: Arc<dyn MessageRepository>,
    context: Arc<dyn PlanningContextReader>,
    clock: Arc<dyn Clock>,
    audit: Arc<dyn AuditSink>,
    rate_limiter: Arc<RateLimiter>,
    history_turns: usize,
    max_message_chars: usize,
}

impl CompanionService {
    #[allow(
        clippy::too_many_arguments,
        reason = "explicit ports, built once at startup"
    )]
    pub fn new(
        provider: Arc<dyn ChatProvider>,
        conversations: Arc<dyn ConversationRepository>,
        messages: Arc<dyn MessageRepository>,
        context: Arc<dyn PlanningContextReader>,
        clock: Arc<dyn Clock>,
        audit: Arc<dyn AuditSink>,
        rate_limiter: Arc<RateLimiter>,
        history_turns: usize,
        max_message_chars: usize,
    ) -> Self {
        Self {
            provider,
            conversations,
            messages,
            context,
            clock,
            audit,
            rate_limiter,
            history_turns: history_turns.max(1),
            max_message_chars: max_message_chars.max(1),
        }
    }

    pub fn model(&self) -> &str {
        self.provider.model()
    }

    pub async fn create_conversation(
        &self,
        owner_id: Uuid,
        title: Option<String>,
    ) -> Result<Conversation, CompanionError> {
        let now = self.clock.now();
        let title = match title {
            Some(title) => {
                let trimmed = title.trim();
                if trimmed.is_empty() {
                    "Nueva conversación".to_string()
                } else {
                    trimmed.chars().take(MAX_TITLE_CHARS).collect()
                }
            }
            None => "Nueva conversación".to_string(),
        };
        let conversation = Conversation {
            id: Uuid::new_v4(),
            owner_id,
            title,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };
        self.conversations.create(&conversation).await?;
        self.record(
            owner_id,
            "companion.conversation.created",
            conversation.id,
            now,
        );
        Ok(conversation)
    }

    pub async fn list_conversations(
        &self,
        owner_id: Uuid,
    ) -> Result<Vec<ConversationSummary>, CompanionError> {
        let conversations = self.conversations.list(owner_id).await?;
        let mut summaries = Vec::with_capacity(conversations.len());
        for conversation in conversations {
            let message_count = self
                .messages
                .count_for_conversation(owner_id, conversation.id)
                .await?;
            summaries.push(ConversationSummary {
                conversation,
                message_count,
            });
        }
        Ok(summaries)
    }

    pub async fn messages(
        &self,
        owner_id: Uuid,
        conversation_id: Uuid,
    ) -> Result<Vec<Message>, CompanionError> {
        self.conversations
            .find(owner_id, conversation_id)
            .await?
            .ok_or(CompanionError::NotFound)?;
        self.messages
            .list_for_conversation(owner_id, conversation_id)
            .await
    }

    pub async fn send(
        &self,
        owner_id: Uuid,
        conversation_id: Uuid,
        content: String,
    ) -> Result<SentMessage, CompanionError> {
        let content = validate_user_content(&content, self.max_message_chars)?;
        if !self.rate_limiter.check(&owner_id.to_string()) {
            return Err(CompanionError::RateLimited);
        }

        self.conversations
            .find(owner_id, conversation_id)
            .await?
            .ok_or(CompanionError::NotFound)?;

        let now = self.clock.now();
        let history = self
            .messages
            .recent_for_context(owner_id, conversation_id, self.history_turns)
            .await?;
        let context = self.context.context(owner_id, now).await?;
        let system = system_prompt(&context);

        let reply = self
            .provider
            .complete(ChatRequest {
                system,
                history: history
                    .into_iter()
                    .map(|message| ChatTurn {
                        role: message.role,
                        content: message.content,
                    })
                    .collect(),
                user: content.clone(),
            })
            .await?;

        let (proposals, warnings) =
            validate_proposals(&reply.proposals, &context, now.date_naive());

        let user_message = Message {
            id: Uuid::new_v4(),
            owner_id,
            conversation_id,
            role: Role::User,
            content,
            proposals: Vec::new(),
            created_at: now,
        };
        let assistant_message = Message {
            id: Uuid::new_v4(),
            owner_id,
            conversation_id,
            role: Role::Assistant,
            content: reply.content,
            proposals: proposals.clone(),
            created_at: now,
        };

        self.messages.append(&user_message).await?;
        self.messages.append(&assistant_message).await?;
        self.conversations
            .touch(owner_id, conversation_id, now)
            .await?;

        self.record(
            owner_id,
            "companion.message.sent",
            assistant_message.id,
            now,
        );

        Ok(SentMessage {
            message: assistant_message,
            proposals,
            warnings,
        })
    }

    pub async fn delete_conversation(
        &self,
        owner_id: Uuid,
        id: Uuid,
    ) -> Result<(), CompanionError> {
        let now = self.clock.now();
        let deleted = self.conversations.soft_delete(owner_id, id, now).await?;
        if !deleted {
            return Err(CompanionError::NotFound);
        }
        self.record(owner_id, "companion.conversation.deleted", id, now);
        Ok(())
    }

    fn record(&self, actor_id: Uuid, action: &'static str, target_id: Uuid, at: DateTime<Utc>) {
        self.audit.record(AuditEvent {
            actor_id,
            action,
            target_id,
            result: "success",
            occurred_at: at,
        });
    }
}

fn validate_proposals(
    raw: &[RawProposal],
    context: &PlanningContext,
    today: NaiveDate,
) -> (Vec<Proposal>, Vec<String>) {
    let goal_names: HashMap<Uuid, String> = context
        .goals
        .iter()
        .map(|goal| (goal.id, goal.name.clone()))
        .collect();

    let mut proposals = Vec::new();
    let mut warnings = Vec::new();

    for (index, proposal) in raw.iter().enumerate() {
        let label = format!("propuesta {}", index + 1);
        match proposal.kind.as_deref().map(str::trim) {
            Some("goal") => match build_goal_proposal(proposal, today) {
                Ok(goal) => proposals.push(goal),
                Err(reason) => warnings.push(format!("{label}: {reason}")),
            },
            Some("contribution") => match build_contribution(proposal, &goal_names, today) {
                Ok(contribution) => proposals.push(contribution),
                Err(reason) => warnings.push(format!("{label}: {reason}")),
            },
            Some(other) => {
                warnings.push(format!("{label}: tipo de propuesta desconocido ({other})"))
            }
            None => warnings.push(format!("{label}: falta el tipo de propuesta")),
        }
    }

    (proposals, warnings)
}

fn build_goal_proposal(proposal: &RawProposal, today: NaiveDate) -> Result<Proposal, String> {
    let name = proposal
        .name
        .as_deref()
        .ok_or_else(|| "falta el nombre de la meta".to_string())?;
    let name = normalize_name(name).map_err(|error| error.to_string())?;

    let amount = proposal
        .target_amount
        .as_deref()
        .ok_or_else(|| "falta el monto objetivo".to_string())?;
    let amount = parse_amount(amount)?;
    let target = Money::new(amount, Currency::Mxn);
    validate_target(&target).map_err(|error| error.to_string())?;

    let target_date = match proposal.target_date.as_deref() {
        None => None,
        Some(raw) if raw.trim().is_empty() || raw.trim().eq_ignore_ascii_case("null") => None,
        Some(raw) => {
            let date = parse_iso_date(raw).ok_or_else(|| "fecha objetivo inválida".to_string())?;
            if date < today {
                return Err("la fecha objetivo ya pasó".to_string());
            }
            Some(date)
        }
    };
    let note = normalize_note(proposal.note.clone()).map_err(|error| error.to_string())?;

    Ok(Proposal::Goal {
        name,
        target_amount: target,
        target_date,
        note,
    })
}

fn build_contribution(
    proposal: &RawProposal,
    goal_names: &HashMap<Uuid, String>,
    today: NaiveDate,
) -> Result<Proposal, String> {
    let raw_goal_id = proposal
        .goal_id
        .as_deref()
        .ok_or_else(|| "falta la meta de la aportación".to_string())?;
    let goal_id =
        Uuid::parse_str(raw_goal_id.trim()).map_err(|_| "goal_id inválido".to_string())?;
    let goal_name = goal_names
        .get(&goal_id)
        .ok_or_else(|| "la meta no existe o está archivada".to_string())?
        .clone();

    let amount = proposal
        .amount
        .as_deref()
        .ok_or_else(|| "falta el monto de la aportación".to_string())?;
    let amount = parse_amount(amount)?;
    if amount <= Decimal::ZERO {
        return Err("el monto debe ser mayor que cero".to_string());
    }
    if amount.scale() > 2 {
        return Err("el monto admite máximo 2 decimales".to_string());
    }

    let raw_date = proposal
        .date
        .as_deref()
        .ok_or_else(|| "falta la fecha de la aportación".to_string())?;
    let date = parse_iso_date(raw_date).ok_or_else(|| "fecha inválida".to_string())?;
    let upper_bound = today.checked_add_days(Days::new(1)).unwrap_or(today);
    if date > upper_bound {
        return Err("la fecha no puede ser futura".to_string());
    }

    Ok(Proposal::Contribution {
        goal_id,
        goal_name,
        amount: Money::new(amount, Currency::Mxn),
        date,
    })
}

fn parse_amount(raw: &str) -> Result<Decimal, String> {
    Decimal::from_str(raw.trim())
        .ok()
        .filter(|value| *value > Decimal::ZERO)
        .ok_or_else(|| "monto inválido".to_string())
}

fn parse_iso_date(raw: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(raw.trim(), "%Y-%m-%d").ok()
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

pub struct TracingAuditSink;

impl AuditSink for TracingAuditSink {
    fn record(&self, event: AuditEvent) {
        tracing::info!(
            actor_id = %event.actor_id,
            action = event.action,
            target_id = %event.target_id,
            result = event.result,
            occurred_at = %event.occurred_at,
            trace_id = request_id::current().as_deref().unwrap_or("-"),
            "companion audit event"
        );
    }
}
