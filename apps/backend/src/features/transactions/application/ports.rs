use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;

use crate::features::transactions::domain::{
    Transaction, TransactionError, TransactionSource, TransactionType,
};

pub const DEFAULT_PAGE_LIMIT: u32 = 50;
pub const MAX_PAGE_LIMIT: u32 = 100;
pub const MAX_QUERY_CHARS: usize = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageRequest {
    pub page: u32,
    pub limit: u32,
}

impl PageRequest {
    pub fn new(page: Option<u32>, limit: Option<u32>) -> Result<Self, TransactionError> {
        let page = page.unwrap_or(1);
        let limit = limit.unwrap_or(DEFAULT_PAGE_LIMIT);
        if page == 0 {
            return Err(TransactionError::Validation(
                "page must be at least 1".into(),
            ));
        }
        if !(1..=MAX_PAGE_LIMIT).contains(&limit) {
            return Err(TransactionError::Validation(format!(
                "limit must be between 1 and {MAX_PAGE_LIMIT}"
            )));
        }
        Ok(Self { page, limit })
    }

    pub fn offset(self) -> i64 {
        i64::from(self.page.saturating_sub(1)) * i64::from(self.limit)
    }
}

impl Default for PageRequest {
    fn default() -> Self {
        Self {
            page: 1,
            limit: DEFAULT_PAGE_LIMIT,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct TransactionFilter {
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
    pub category_id: Option<Uuid>,
    pub source: Option<TransactionSource>,
    pub q: Option<String>,
    pub transaction_type: Option<TransactionType>,
}

impl TransactionFilter {
    pub fn validate(mut self) -> Result<Self, TransactionError> {
        if let (Some(from), Some(to)) = (self.from, self.to) {
            if from > to {
                return Err(TransactionError::Validation(
                    "from must be on or before to".into(),
                ));
            }
        }
        if let Some(q) = self.q.take() {
            let q = q.trim();
            if q.chars().count() > MAX_QUERY_CHARS {
                return Err(TransactionError::Validation(format!(
                    "q must be at most {MAX_QUERY_CHARS} characters"
                )));
            }
            self.q = if q.is_empty() {
                None
            } else {
                Some(q.to_string())
            };
        }
        Ok(self)
    }
}

#[derive(Debug, Clone)]
pub struct TransactionPage {
    pub items: Vec<Transaction>,
    pub page: u32,
    pub limit: u32,
    pub total: i64,
}

#[derive(Debug, Clone)]
pub struct AuditEvent {
    pub actor_id: Uuid,
    pub action: &'static str,
    pub target_id: Uuid,
    pub result: &'static str,
    pub occurred_at: DateTime<Utc>,
}

pub trait AuditSink: Send + Sync {
    fn record(&self, event: AuditEvent);
}

pub trait Clock: Send + Sync {
    fn now(&self) -> DateTime<Utc>;
}

#[async_trait]
pub trait TransactionRepository: Send + Sync {
    async fn create(&self, transaction: &Transaction) -> Result<(), TransactionError>;

    async fn find_by_id(
        &self,
        owner_id: Uuid,
        id: Uuid,
    ) -> Result<Option<Transaction>, TransactionError>;

    async fn update(
        &self,
        owner_id: Uuid,
        transaction: &Transaction,
    ) -> Result<(), TransactionError>;

    async fn soft_delete(
        &self,
        owner_id: Uuid,
        id: Uuid,
        deleted_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Result<bool, TransactionError>;

    async fn list(
        &self,
        owner_id: Uuid,
        filter: &TransactionFilter,
        page: PageRequest,
    ) -> Result<Vec<Transaction>, TransactionError>;

    async fn count(
        &self,
        owner_id: Uuid,
        filter: &TransactionFilter,
    ) -> Result<i64, TransactionError>;
}
