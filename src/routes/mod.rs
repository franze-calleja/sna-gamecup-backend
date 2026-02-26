pub mod auth;
pub mod health;
pub mod users;

use axum::Router;
use crate::state::AppState;

/// Combines all route modules into a single router.
pub fn api_router() -> Router<AppState> {
    Router::new()
        .nest("/health", health::router())
        .nest("/auth", auth::router())
        .nest("/users", users::router())
}
