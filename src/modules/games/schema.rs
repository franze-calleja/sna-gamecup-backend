use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

use crate::models::game::Game;

/// Public representation of a game in the catalog.
#[derive(Debug, Serialize, ToSchema)]
pub struct GameResponse {
    pub id: Uuid,
    pub title: String,
    pub category: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl From<Game> for GameResponse {
    fn from(g: Game) -> Self {
        Self {
            id: g.id,
            title: g.title,
            category: g.category,
            created_at: g.created_at,
        }
    }
}

/// Request body for adding a game to the catalog.
#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateGameRequest {
    #[validate(length(min = 1, max = 100))]
    pub title: String,
    #[validate(length(min = 1, max = 50))]
    pub category: Option<String>,
}
