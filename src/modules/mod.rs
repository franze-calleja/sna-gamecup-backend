pub mod auth;
pub mod games;
pub mod health;
pub mod players;
pub mod quotes;
pub mod sessions;
pub mod stats;
pub mod users;

use axum::Router;

use crate::state::AppState;

/// Combines all feature modules into a single router mounted at /api/v1.
pub fn api_router() -> Router<AppState> {
    Router::new()
        .nest("/health", health::router())
        .nest("/auth", auth::router())
        .nest("/users", users::router())
        .nest("/players", players::router())
        .nest("/games", games::router())
        .nest("/sessions", sessions::router())
        .nest("/stats", stats::router())
        .nest("/quotes", quotes::router())
}
