use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

use crate::modules::stats::schema::PlayerRef;

/// A trash-talk quote set by the current monthly leader.
#[derive(Debug, Serialize, ToSchema)]
pub struct QuoteResponse {
    pub id: Uuid,
    pub text: String,
    pub player: PlayerRef,
    pub set_at: DateTime<Utc>,
}

/// Request body for setting or replacing the active quote.
#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct SetQuoteRequest {
    pub player_id: Uuid,
    #[validate(length(min = 1, max = 280))]
    pub text: String,
}
