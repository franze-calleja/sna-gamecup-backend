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
        .route("/", post(routes::create_player).get(routes::list_players))
        .route(
            "/{id}",
            get(routes::get_player)
                .patch(routes::update_player)
                .delete(routes::delete_player),
        )
}
