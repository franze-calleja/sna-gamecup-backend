use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

// ── Shared embedded types ─────────────────────────────────────────────────────

#[derive(Debug, Serialize, ToSchema)]
pub struct PlayerRef {
    pub id: Uuid,
    pub display_name: String,
}

// ── Monthly stats ─────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize, IntoParams)]
pub struct MonthlyStatsQuery {
    /// Target year (defaults to current year)
    pub year: Option<i32>,
    /// Target month 1–12 (defaults to current month)
    pub month: Option<u32>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlayerMonthlyStanding {
    pub player: PlayerRef,
    pub wins: i64,
    pub losses: i64,
    pub total_points: i64,
    pub win_rate: f64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MonthlyStatsResponse {
    pub year: i32,
    pub month: u32,
    pub month_name: String,
    pub standings: Vec<PlayerMonthlyStanding>,
    pub total_sessions: i64,
    pub leader: Option<PlayerRef>,
}

// ── Yearly stats ──────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize, IntoParams)]
pub struct YearlyStatsQuery {
    /// Target year (defaults to current year)
    pub year: Option<i32>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MonthlyCrown {
    pub month: u32,
    pub month_name: String,
    pub winner: Option<PlayerRef>,
    pub wins: Option<i64>,
    pub total_sessions: Option<i64>,
    pub note: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct YearlyPlayerStanding {
    pub player: PlayerRef,
    pub monthly_crowns_won: i64,
    pub total_wins: i64,
    pub total_sessions: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct YearlyStatsResponse {
    pub year: i32,
    pub monthly_crowns: Vec<MonthlyCrown>,
    pub yearly_standings: Vec<YearlyPlayerStanding>,
    pub current_yearly_leader: Option<PlayerRef>,
}

// ── Game stats ────────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize, IntoParams)]
pub struct GameStatsQuery {
    /// Filter to a specific player's stats
    pub player_id: Option<Uuid>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct GameRef {
    pub id: Uuid,
    pub title: String,
    pub category: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlayerGameStat {
    pub player: PlayerRef,
    pub wins: i64,
    pub losses: i64,
    pub win_rate: f64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct GameStatsEntry {
    pub game: GameRef,
    pub total_sessions: i64,
    pub player_stats: Vec<PlayerGameStat>,
}

// ── Activity feed ─────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize, IntoParams)]
pub struct ActivityQuery {
    /// Number of entries to return (default: 10, max: 50)
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ActivityEntry {
    pub session_id: Uuid,
    pub game_title: String,
    pub winner_name: String,
    pub winner_points: i32,
    pub played_at: DateTime<Utc>,
    pub relative_time: String,
}
