pub mod health;

use axum::Router;
use axum::routing::get;
use tower_http::trace::TraceLayer;

use crate::state::AppState;

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health::health))
        .route("/health/db", get(health::health_db))
        .nest("/api/v1", api_v1())
        .with_state(state)
        .layer(TraceLayer::new_for_http())
}

fn api_v1() -> Router<AppState> {
    Router::new()
}
