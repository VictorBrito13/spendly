mod dto;
mod handlers;

use axum::Router;
use axum::routing::{get, patch};

use crate::features::catalogs::domain::CatalogError;
use crate::shared::error::AppError;
use crate::shared::state::AppState;

pub use crate::features::auth::adapters::http::AuthUser;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/categories", get(handlers::list_categories))
        .route("/custodians", get(handlers::list_custodians))
        .route("/assets", get(handlers::list_assets))
        .route(
            "/admin/catalogs/categories",
            get(handlers::admin_list_categories).post(handlers::create_category),
        )
        .route(
            "/admin/catalogs/categories/{id}",
            patch(handlers::update_category).delete(handlers::delete_category),
        )
        .route(
            "/admin/catalogs/custodians",
            get(handlers::admin_list_custodians).post(handlers::create_custodian),
        )
        .route(
            "/admin/catalogs/custodians/{id}",
            patch(handlers::update_custodian).delete(handlers::delete_custodian),
        )
        .route(
            "/admin/catalogs/assets",
            get(handlers::admin_list_assets).post(handlers::create_asset),
        )
        .route(
            "/admin/catalogs/assets/{id}",
            patch(handlers::update_asset).delete(handlers::delete_asset),
        )
}

impl From<CatalogError> for AppError {
    fn from(err: CatalogError) -> Self {
        match err {
            CatalogError::NotFound => {
                AppError::not_found("catalog_not_found", "catalog entry not found")
            }
            CatalogError::DuplicateName => AppError::conflict(
                "duplicate_catalog_name",
                "a catalog entry with that name already exists",
            ),
            CatalogError::DuplicateSymbol => AppError::conflict(
                "duplicate_asset_symbol",
                "an asset with that symbol already exists",
            ),
            CatalogError::InUse { count } => AppError::conflict(
                "catalog_in_use",
                format!("catalog entry is in use in {count} records"),
            ),
            CatalogError::Validation(message) => AppError::validation(message),
            CatalogError::Internal => AppError::Internal,
        }
    }
}
