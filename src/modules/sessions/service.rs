use chrono::{DateTime, TimeZone, Utc};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    models::session::Session,
    state::AppState,
};

use super::schema::{
    CreateSessionRequest, GameInSession, ListSessionsQuery, PaginatedSessionsResponse,
    PlayerInSession, SessionResponse, UpdateSessionRequest,
};

/// Flat row returned by the JOIN query — internal to this module.
#[derive(FromRow)]
struct SessionRow {
    id: Uuid,
    winner_points: i32,
    loser_points: i32,
    played_at: DateTime<Utc>,
    notes: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    game_id: Uuid,
    game_title: String,
    game_category: Option<String>,
    winner_id: Uuid,
    winner_display_name: String,
    loser_id: Uuid,
    loser_display_name: String,
}

impl From<SessionRow> for SessionResponse {
    fn from(row: SessionRow) -> Self {
        Self {
            id: row.id,
            game: GameInSession {
                id: row.game_id,
                title: row.game_title,
                category: row.game_category,
            },
            winner: PlayerInSession {
                id: row.winner_id,
                display_name: row.winner_display_name,
            },
            loser: PlayerInSession {
                id: row.loser_id,
                display_name: row.loser_display_name,
            },
            winner_points: row.winner_points,
            loser_points: row.loser_points,
            played_at: row.played_at,
            notes: row.notes,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

const SESSION_JOIN_SELECT: &str = r#"
    SELECT
        s.id,
        s.winner_points,
        s.loser_points,
        s.played_at,
        s.notes,
        s.created_at,
        s.updated_at,
        g.id           AS game_id,
        g.title        AS game_title,
        g.category     AS game_category,
        w.id           AS winner_id,
        w.display_name AS winner_display_name,
        l.id           AS loser_id,
        l.display_name AS loser_display_name
    FROM sessions s
    JOIN games   g ON s.game_id   = g.id
    JOIN players w ON s.winner_id = w.id
    JOIN players l ON s.loser_id  = l.id
"#;

async fn fetch_by_id(state: &AppState, id: Uuid) -> AppResult<SessionResponse> {
    let query = format!("{} WHERE s.id = $1", SESSION_JOIN_SELECT);
    let row = sqlx::query_as::<_, SessionRow>(&query)
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Session {} not found", id)))?;

    Ok(SessionResponse::from(row))
}

pub async fn create_session(
    state: &AppState,
    payload: CreateSessionRequest,
) -> AppResult<SessionResponse> {
    if payload.winner_id == payload.loser_id {
        return Err(AppError::Validation(
            "winner_id and loser_id must be different players".to_string(),
        ));
    }

    if payload.played_at > Utc::now() {
        return Err(AppError::Validation(
            "played_at cannot be in the future".to_string(),
        ));
    }

    let id = sqlx::query_scalar::<_, Uuid>(
        r#"
        INSERT INTO sessions (game_id, winner_id, loser_id, winner_points, loser_points, played_at, notes)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING id
        "#,
    )
    .bind(payload.game_id)
    .bind(payload.winner_id)
    .bind(payload.loser_id)
    .bind(payload.winner_points)
    .bind(payload.loser_points)
    .bind(payload.played_at)
    .bind(payload.notes.as_deref())
    .fetch_one(&state.db)
    .await
    .map_err(|e| match e {
        sqlx::Error::Database(ref db_err) => {
            let msg = db_err.message();
            if msg.contains("sessions_game_id_fkey") {
                AppError::NotFound("Specified game does not exist".to_string())
            } else if msg.contains("sessions_winner_id_fkey") {
                AppError::NotFound("Specified winner player does not exist".to_string())
            } else if msg.contains("sessions_loser_id_fkey") {
                AppError::NotFound("Specified loser player does not exist".to_string())
            } else if msg.contains("sessions_players_differ") {
                AppError::Validation(
                    "winner_id and loser_id must be different players".to_string(),
                )
            } else {
                AppError::Database(e)
            }
        }
        _ => AppError::Database(e),
    })?;

    fetch_by_id(state, id).await
}

pub async fn list_sessions(
    state: &AppState,
    query: ListSessionsQuery,
) -> AppResult<PaginatedSessionsResponse> {
    let limit = query.limit.unwrap_or(20).min(100).max(1);
    let offset = query.offset.unwrap_or(0).max(0);

    // Convert NaiveDate bounds to start/end of day in UTC
    let from_dt = query
        .from
        .and_then(|d| d.and_hms_opt(0, 0, 0))
        .map(|dt| Utc.from_utc_datetime(&dt));
    let to_dt = query
        .to
        .and_then(|d| d.and_hms_opt(23, 59, 59))
        .map(|dt| Utc.from_utc_datetime(&dt));

    let filter_clause = r#"
        WHERE ($1::uuid       IS NULL OR s.game_id = $1)
          AND ($2::uuid       IS NULL OR s.winner_id = $2 OR s.loser_id = $2)
          AND ($3::timestamptz IS NULL OR s.played_at >= $3)
          AND ($4::timestamptz IS NULL OR s.played_at <= $4)
    "#;

    let list_query = format!(
        "{} {} ORDER BY s.played_at DESC LIMIT $5 OFFSET $6",
        SESSION_JOIN_SELECT, filter_clause
    );
    let count_query = format!(
        "SELECT COUNT(*) FROM sessions s {} ",
        filter_clause
    );

    let rows = sqlx::query_as::<_, SessionRow>(&list_query)
        .bind(query.game_id)
        .bind(query.player_id)
        .bind(from_dt)
        .bind(to_dt)
        .bind(limit)
        .bind(offset)
        .fetch_all(&state.db)
        .await?;

    let total = sqlx::query_scalar::<_, i64>(&count_query)
        .bind(query.game_id)
        .bind(query.player_id)
        .bind(from_dt)
        .bind(to_dt)
        .fetch_one(&state.db)
        .await?;

    Ok(PaginatedSessionsResponse {
        data: rows.into_iter().map(SessionResponse::from).collect(),
        total,
        limit,
        offset,
    })
}

pub async fn get_session(state: &AppState, id: Uuid) -> AppResult<SessionResponse> {
    fetch_by_id(state, id).await
}

pub async fn update_session(
    state: &AppState,
    id: Uuid,
    payload: UpdateSessionRequest,
) -> AppResult<SessionResponse> {
    let existing = sqlx::query_as::<_, Session>("SELECT * FROM sessions WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Session {} not found", id)))?;

    if let Some(played_at) = payload.played_at {
        if played_at > Utc::now() {
            return Err(AppError::Validation(
                "played_at cannot be in the future".to_string(),
            ));
        }
    }

    let winner_points = payload.winner_points.unwrap_or(existing.winner_points);
    let loser_points = payload.loser_points.unwrap_or(existing.loser_points);
    let played_at = payload.played_at.unwrap_or(existing.played_at);
    // None = keep existing; Some(value) = update (pass "" to clear notes)
    let notes = payload.notes.or(existing.notes);

    sqlx::query(
        r#"
        UPDATE sessions
        SET winner_points = $2, loser_points = $3, played_at = $4, notes = $5
        WHERE id = $1
        "#,
    )
    .bind(id)
    .bind(winner_points)
    .bind(loser_points)
    .bind(played_at)
    .bind(notes)
    .execute(&state.db)
    .await?;

    fetch_by_id(state, id).await
}

pub async fn delete_session(state: &AppState, id: Uuid) -> AppResult<()> {
    let result = sqlx::query("DELETE FROM sessions WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Session {} not found", id)));
    }

    Ok(())
}
