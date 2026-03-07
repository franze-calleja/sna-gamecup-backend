pub mod routes;
pub mod schema;
pub mod service;

use axum::{routing::get, Router};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/monthly", get(routes::get_monthly_stats))
        .route("/yearly", get(routes::get_yearly_stats))
        .route("/games", get(routes::get_game_stats))
        .route("/activity", get(routes::get_activity))
}
