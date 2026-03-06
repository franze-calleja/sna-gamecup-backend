use axum::{routing::get, Json, Router};
use serde_json::{json, Value};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/", get(health_check))
}

/// GET /health — simple liveness probe.
#[utoipa::path(
    get,
    path = "/api/v1/health",
    tag = "health",
    responses(
        (status = 200, description = "Service is healthy"),
    )
)]
pub(crate) async fn health_check() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "sna-game-cup-backend",
    }))
}
