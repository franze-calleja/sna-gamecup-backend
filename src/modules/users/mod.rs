pub mod routes;
pub mod schema;
pub mod service;

use axum::{routing::get, Router};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/me", get(routes::get_me))
        .route("/{id}", get(routes::get_user_by_id))
}
