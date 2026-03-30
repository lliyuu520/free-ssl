mod certificates;
mod health;

use axum::{
    routing::{get, post},
    Router,
};
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::store::AppState;

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(health::health))
        .route("/api/dashboard", get(certificates::dashboard))
        .route("/api/certificates", get(certificates::list_certificates).post(certificates::create_certificate))
        .route("/api/certificates/:id", get(certificates::get_certificate).put(certificates::update_certificate))
        .route("/api/certificates/:id/actions/:action", post(certificates::run_action))
        .route("/api/tasks", get(certificates::list_tasks))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
