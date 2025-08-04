use std::sync::Arc;
use axum::routing::get;
use axum::Router;
use crate::app_server::application_server::AppState;

pub fn get_base_route() -> Router<Arc<AppState>> {
    Router::new().route("/health-check", get(|| async { "OK" }))
}
