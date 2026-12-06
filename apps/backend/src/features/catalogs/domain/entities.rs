use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::enums::{AssetClass, AssetKind, CustodianType};

#[derive(Debug, Clone)]
pub struct Category {
    pub id: Uuid,
    pub name: String,
    pub counts_as_real_spending: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct Custodian {
    pub id: Uuid,
    pub name: String,
    pub custodian_type: CustodianType,
    pub active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct Asset {
    pub id: Uuid,
    pub symbol: String,
    pub class: AssetClass,
    pub kind: Option<AssetKind>,
    pub decimals: u8,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
