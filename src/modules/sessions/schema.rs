use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;
use validator::Validate;

/// Embedded game info inside a session response.
#[derive(Debug, Serialize, ToSchema)]
pub struct GameInSession {
    pub id: Uuid,
    pub title: String,
    pub category: Option<String>,
}

/// Embedded player info inside a session response.
#[derive(Debug, Serialize, ToSchema)]
pub struct PlayerInSession {
    pub id: Uuid,
    pub display_name: String,
}

/// Full session with embedded game and player details.
#[derive(Debug, Serialize, ToSchema)]
pub struct SessionResponse {
    pub id: Uuid,
    pub game: GameInSession,
    pub winner: PlayerInSession,
    pub loser: PlayerInSession,
    pub winner_points: i32,
    pub loser_points: i32,
    pub played_at: DateTime<Utc>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Paginated wrapper returned by the list endpoint.
#[derive(Debug, Serialize, ToSchema)]
pub struct PaginatedSessionsResponse {
    pub data: Vec<SessionResponse>,
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
}

/// Request body for logging a new game result.
#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateSessionRequest {
    pub game_id: Uuid,
    pub winner_id: Uuid,
    pub loser_id: Uuid,
    #[validate(range(min = 0))]
    pub winner_points: i32,
    #[validate(range(min = 0))]
    pub loser_points: i32,
    pub played_at: DateTime<Utc>,
    #[validate(length(max = 500))]
    pub notes: Option<String>,
}

/// Request body for editing an existing session. All fields are optional.
#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateSessionRequest {
    #[validate(range(min = 0))]
    pub winner_points: Option<i32>,
    #[validate(range(min = 0))]
    pub loser_points: Option<i32>,
    pub played_at: Option<DateTime<Utc>>,
    #[validate(length(max = 500))]
    pub notes: Option<String>,
}

/// Query parameters for filtering and paginating sessions.
#[derive(Debug, Deserialize, IntoParams)]
pub struct ListSessionsQuery {
    /// Max results to return (default: 20, max: 100)
    pub limit: Option<i64>,
    /// Pagination offset (default: 0)
    pub offset: Option<i64>,
    /// Filter sessions involving a specific player (as winner or loser)
    pub player_id: Option<Uuid>,
    /// Filter sessions for a specific game
    pub game_id: Option<Uuid>,
    /// Sessions on or after this date (YYYY-MM-DD)
    pub from: Option<NaiveDate>,
    /// Sessions on or before this date (YYYY-MM-DD)
    pub to: Option<NaiveDate>,
}
