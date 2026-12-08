pub mod ports;
pub mod prompt;
pub mod service;

pub use ports::{
    AuditEvent, AuditSink, ChatProvider, ChatReply, ChatRequest, ChatTurn, Clock,
    ConversationRepository, GoalContext, MessageRepository, PlanningContext, PlanningContextReader,
    RawProposal,
};
pub use service::{
    CompanionService, ConversationSummary, SentMessage, SystemClock, TracingAuditSink,
};
