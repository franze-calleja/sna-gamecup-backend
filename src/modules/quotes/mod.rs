pub mod routes;
pub mod schema;
pub mod service;

use axum::{
    routing::get,
    Router,
};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/active",
            get(routes::get_active_quote)
                .put(routes::set_active_quote)
                .delete(routes::delete_active_quote),
        )
}
