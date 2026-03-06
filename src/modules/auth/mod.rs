pub mod routes;
pub mod schema;
pub mod service;

use axum::{routing::post, Router};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/register", post(routes::register))
        .route("/login", post(routes::login))
}
