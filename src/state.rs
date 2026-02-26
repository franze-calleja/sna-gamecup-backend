use sqlx::PgPool;
use std::sync::Arc;

use crate::config::Config;

/// Shared application state passed to all route handlers via `axum::Extension`.
#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub config: Arc<Config>,
}

impl AppState {
    pub fn new(db: PgPool, config: Config) -> Self {
        Self {
            db,
            config: Arc::new(config),
        }
    }
}
