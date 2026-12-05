use async_trait::async_trait;
use uuid::Uuid;

use crate::features::catalogs::domain::{Asset, CatalogError, Category, Custodian};

pub const DEFAULT_LIMIT: u32 = 100;
pub const MAX_LIMIT: u32 = 500;

#[derive(Debug, Clone)]
pub struct CatalogFilter {
    pub q: Option<String>,
    pub active: Option<bool>,
    pub limit: u32,
    pub offset: u32,
}

impl CatalogFilter {
    pub fn new(
        q: Option<String>,
        active: Option<bool>,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Self {
        Self {
            q,
            active,
            limit: limit.unwrap_or(DEFAULT_LIMIT),
            offset: offset.unwrap_or(0),
        }
    }
}

impl Default for CatalogFilter {
    fn default() -> Self {
        Self {
            q: None,
            active: None,
            limit: DEFAULT_LIMIT,
            offset: 0,
        }
    }
}

#[async_trait]
pub trait CategoryRepository: Send + Sync {
    async fn list(&self, filter: &CatalogFilter) -> Result<Vec<Category>, CatalogError>;
    async fn count(&self, filter: &CatalogFilter) -> Result<i64, CatalogError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Category>, CatalogError>;
    async fn create(&self, category: &Category) -> Result<(), CatalogError>;
    async fn update(&self, category: &Category) -> Result<(), CatalogError>;
    async fn delete(&self, id: Uuid) -> Result<(), CatalogError>;
    async fn name_exists(&self, name: &str, exclude_id: Option<Uuid>)
    -> Result<bool, CatalogError>;
    async fn usage_count(&self, id: Uuid) -> Result<i64, CatalogError>;
}

#[async_trait]
pub trait CustodianRepository: Send + Sync {
    async fn list(&self, filter: &CatalogFilter) -> Result<Vec<Custodian>, CatalogError>;
    async fn count(&self, filter: &CatalogFilter) -> Result<i64, CatalogError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Custodian>, CatalogError>;
    async fn create(&self, custodian: &Custodian) -> Result<(), CatalogError>;
    async fn update(&self, custodian: &Custodian) -> Result<(), CatalogError>;
    async fn delete(&self, id: Uuid) -> Result<(), CatalogError>;
    async fn name_exists(&self, name: &str, exclude_id: Option<Uuid>)
    -> Result<bool, CatalogError>;
    async fn usage_count(&self, id: Uuid) -> Result<i64, CatalogError>;
}

#[async_trait]
pub trait AssetRepository: Send + Sync {
    async fn list(&self, filter: &CatalogFilter) -> Result<Vec<Asset>, CatalogError>;
    async fn count(&self, filter: &CatalogFilter) -> Result<i64, CatalogError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Asset>, CatalogError>;
    async fn create(&self, asset: &Asset) -> Result<(), CatalogError>;
    async fn update(&self, asset: &Asset) -> Result<(), CatalogError>;
    async fn delete(&self, id: Uuid) -> Result<(), CatalogError>;
    async fn symbol_exists(
        &self,
        symbol: &str,
        exclude_id: Option<Uuid>,
    ) -> Result<bool, CatalogError>;
    async fn usage_count(&self, id: Uuid) -> Result<i64, CatalogError>;
}
