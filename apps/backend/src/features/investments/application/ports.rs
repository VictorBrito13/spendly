use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;

use crate::features::investments::domain::{
    AssetInfo, BalanceSnapshot, CustodianInfo, InvestmentError, InvestmentOp, InvestmentOpType,
    OpSource,
};

pub const DEFAULT_LIMIT: u32 = 50;
pub const MAX_LIMIT: u32 = 200;

pub trait Clock: Send + Sync {
    fn now(&self) -> DateTime<Utc>;
    fn today(&self) -> NaiveDate;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }

    fn today(&self) -> NaiveDate {
        chrono::Local::now().date_naive()
    }
}

#[derive(Debug, Clone, Default)]
pub struct OpFilter {
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
    pub asset_id: Option<Uuid>,
    pub custodian_id: Option<Uuid>,
    pub op_type: Option<InvestmentOpType>,
    pub cursor: Option<Uuid>,
    pub limit: u32,
}

impl OpFilter {
    pub fn limit_or_default(&self) -> u32 {
        if self.limit == 0 {
            DEFAULT_LIMIT
        } else {
            self.limit.min(MAX_LIMIT)
        }
    }
}

#[async_trait]
pub trait InvestmentOpRepository: Send + Sync {
    async fn list(
        &self,
        owner_id: Uuid,
        filter: &OpFilter,
    ) -> Result<Vec<InvestmentOp>, InvestmentError>;

    async fn find_live(
        &self,
        owner_id: Uuid,
        id: Uuid,
    ) -> Result<Option<InvestmentOp>, InvestmentError>;

    async fn find_by_external_id(
        &self,
        owner_id: Uuid,
        source: OpSource,
        external_id: &str,
    ) -> Result<Option<InvestmentOp>, InvestmentError>;

    async fn list_live_until(
        &self,
        owner_id: Uuid,
        as_of: NaiveDate,
    ) -> Result<Vec<InvestmentOp>, InvestmentError>;

    async fn timeline(&self, owner_id: Uuid) -> Result<Vec<InvestmentOp>, InvestmentError>;

    async fn create(&self, op: &InvestmentOp) -> Result<(), InvestmentError>;

    async fn create_pair(
        &self,
        first: &InvestmentOp,
        second: &InvestmentOp,
    ) -> Result<(), InvestmentError>;

    async fn update(&self, op: &InvestmentOp) -> Result<(), InvestmentError>;

    async fn soft_delete(
        &self,
        owner_id: Uuid,
        id: Uuid,
        deleted_at: DateTime<Utc>,
    ) -> Result<(), InvestmentError>;
}

#[async_trait]
pub trait BalanceSnapshotRepository: Send + Sync {
    async fn create(&self, snapshot: &BalanceSnapshot) -> Result<(), InvestmentError>;

    async fn list_for_owner(
        &self,
        owner_id: Uuid,
        from: NaiveDate,
        to: NaiveDate,
    ) -> Result<Vec<BalanceSnapshot>, InvestmentError>;
}

#[async_trait]
pub trait InvestmentCatalogReader: Send + Sync {
    async fn asset(&self, id: Uuid) -> Result<Option<AssetInfo>, InvestmentError>;
    async fn custodian(&self, id: Uuid) -> Result<Option<CustodianInfo>, InvestmentError>;
}
