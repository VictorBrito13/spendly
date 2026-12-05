pub mod adapters;
pub mod application;
pub mod domain;

use std::sync::Arc;

use sqlx::MySqlPool;

use adapters::persistence::MySqlTransactionRepository;
use application::{SystemClock, TracingAuditSink};

pub use application::TransactionService;

/// Builds the transaction service for the shared `AppState`.
pub fn build(pool: MySqlPool) -> Arc<TransactionService> {
    Arc::new(TransactionService::new(
        Arc::new(MySqlTransactionRepository::new(pool)),
        Arc::new(SystemClock),
        Arc::new(TracingAuditSink),
    ))
}
