pub mod routes;
pub mod schema;
pub mod service;

use axum::{
    routing::{get, post},
    Router,
};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", post(routes::create_game).get(routes::list_games))
        .route(
            "/{id}",
            get(routes::get_game).delete(routes::delete_game),
        )
}
