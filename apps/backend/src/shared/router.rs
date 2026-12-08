use axum::Router;
use axum::middleware;
use tower_http::trace::TraceLayer;

use crate::features;
use crate::shared::rate_limit;
use crate::shared::request_id;
use crate::shared::state::AppState;

/// Builds the application router: feature routers + shared layers.
pub fn build(state: AppState) -> Router {
    let api = api_v1(&state);
    Router::new()
        .merge(features::health::router())
        .nest("/api/v1", api)
        .layer(middleware::from_fn_with_state(
            state.clone(),
            rate_limit::middleware,
        ))
        .layer(TraceLayer::new_for_http())
        .layer(middleware::from_fn(request_id::middleware))
        .with_state(state)
}

fn api_v1(state: &AppState) -> Router<AppState> {
    Router::new()
        .merge(features::auth::adapters::http::router())
        .merge(features::catalogs::adapters::http::router())
        .merge(features::transactions::adapters::http::router())
        .merge(features::investments::adapters::http::router(
            state.investments.clone(),
        ))
        .merge(features::prices::adapters::http::router(
            state.prices.clone(),
        ))
        .merge(features::dashboards::adapters::http::router(
            state.dashboards.clone(),
        ))
        .merge(features::imports::adapters::http::router(
            state.imports.clone(),
        ))
        .merge(features::goals::adapters::http::router())
        .merge(features::capture::adapters::http::router())
        .merge(features::companion::adapters::http::router())
}
