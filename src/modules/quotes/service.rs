use chrono::{Datelike, Utc};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    models::quote::Quote,
    state::AppState,
};

use super::schema::{QuoteResponse, SetQuoteRequest};
use crate::modules::stats::schema::PlayerRef;

#[derive(FromRow)]
struct QuoteWithPlayer {
    id: Uuid,
    text: String,
    set_at: chrono::DateTime<Utc>,
    player_id: Uuid,
    display_name: String,
}

pub async fn get_active_quote(state: &AppState) -> AppResult<Option<QuoteResponse>> {
    let row = sqlx::query_as::<_, QuoteWithPlayer>(
        r#"
        SELECT q.id, q.text, q.set_at, p.id AS player_id, p.display_name
        FROM quotes q
        JOIN players p ON q.player_id = p.id
        WHERE q.is_active = TRUE
        LIMIT 1
        "#,
    )
    .fetch_optional(&state.db)
    .await?;

    Ok(row.map(|r| QuoteResponse {
        id: r.id,
        text: r.text,
        player: PlayerRef { id: r.player_id, display_name: r.display_name },
        set_at: r.set_at,
    }))
}

pub async fn set_active_quote(
    state: &AppState,
    payload: SetQuoteRequest,
) -> AppResult<QuoteResponse> {
    // Verify player exists
    let player = sqlx::query_as::<_, (Uuid, String)>(
        "SELECT id, display_name FROM players WHERE id = $1 AND is_active = TRUE",
    )
    .bind(payload.player_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Player not found".to_string()))?;

    // Verify player is the current monthly leader (most wins this month)
    let now = Utc::now();
    let leader_id = sqlx::query_scalar::<_, Option<Uuid>>(
        r#"
        SELECT winner_id
        FROM sessions
        WHERE EXTRACT(YEAR  FROM played_at) = $1
          AND EXTRACT(MONTH FROM played_at) = $2
        GROUP BY winner_id
        ORDER BY COUNT(*) DESC
        LIMIT 1
        "#,
    )
    .bind(now.year())
    .bind(now.month() as i32)
    .fetch_optional(&state.db)
    .await?
    .flatten();

    if leader_id != Some(payload.player_id) {
        return Err(AppError::Forbidden(
            "Only the current monthly leader can set the active quote".to_string(),
        ));
    }

    // Deactivate any existing active quote
    sqlx::query("UPDATE quotes SET is_active = FALSE WHERE is_active = TRUE")
        .execute(&state.db)
        .await?;

    // Insert new active quote
    let quote = sqlx::query_as::<_, Quote>(
        r#"
        INSERT INTO quotes (player_id, text, is_active)
        VALUES ($1, $2, TRUE)
        RETURNING *
        "#,
    )
    .bind(payload.player_id)
    .bind(&payload.text)
    .fetch_one(&state.db)
    .await?;

    Ok(QuoteResponse {
        id: quote.id,
        text: quote.text,
        player: PlayerRef { id: player.0, display_name: player.1 },
        set_at: quote.set_at,
    })
}

pub async fn delete_active_quote(state: &AppState) -> AppResult<()> {
    sqlx::query("UPDATE quotes SET is_active = FALSE WHERE is_active = TRUE")
        .execute(&state.db)
        .await?;
    Ok(())
}
