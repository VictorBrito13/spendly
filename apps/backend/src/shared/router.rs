use axum::Router;
use axum::middleware;
use tower_http::trace::TraceLayer;

use crate::features;
use crate::shared::rate_limit;
use crate::shared::request_id;
use crate::shared::state::AppState;

/// Builds the application router: feature routers + shared layers.
pub fn build(state: AppState) -> Router {
    Router::new()
        .merge(features::health::router())
        .nest("/api/v1", api_v1())
        .layer(middleware::from_fn_with_state(
            state.clone(),
            rate_limit::middleware,
        ))
        .layer(TraceLayer::new_for_http())
        .layer(middleware::from_fn(request_id::middleware))
        .with_state(state)
}

fn api_v1() -> Router<AppState> {
    Router::new()
        .merge(features::auth::adapters::http::router())
        .merge(features::catalogs::adapters::http::router())
}
