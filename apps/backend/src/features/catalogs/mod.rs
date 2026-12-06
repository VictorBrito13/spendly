pub mod adapters;
pub mod application;
pub mod domain;

use std::sync::Arc;

use sqlx::MySqlPool;

use adapters::persistence::{
    MySqlAssetRepository, MySqlCategoryRepository, MySqlCustodianRepository,
};
use application::CatalogService;

/// Builds the catalog service from the shared pool.
pub fn build(pool: MySqlPool) -> Arc<CatalogService> {
    Arc::new(CatalogService::new(
        Arc::new(MySqlCategoryRepository::new(pool.clone())),
        Arc::new(MySqlCustodianRepository::new(pool.clone())),
        Arc::new(MySqlAssetRepository::new(pool)),
    ))
}
