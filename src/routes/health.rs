use axum::{routing::get, Json, Router};
use serde_json::{json, Value};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/", get(health_check))
}

/// GET /health — simple liveness probe.
async fn health_check() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "sna-game-cup-backend",
    }))
}
