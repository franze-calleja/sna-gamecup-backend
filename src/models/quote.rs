use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Quote {
    pub id: Uuid,
    pub player_id: Uuid,
    pub text: String,
    pub is_active: bool,
    pub set_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}
