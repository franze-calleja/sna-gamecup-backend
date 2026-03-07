use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    models::player::Player,
    state::AppState,
};

use super::schema::{CreatePlayerRequest, PlayerResponse, UpdatePlayerRequest};

pub async fn create_player(
    state: &AppState,
    payload: CreatePlayerRequest,
) -> AppResult<PlayerResponse> {
    let player = sqlx::query_as::<_, Player>(
        r#"
        INSERT INTO players (display_name, avatar_url)
        VALUES ($1, $2)
        RETURNING *
        "#,
    )
    .bind(&payload.display_name)
    .bind(&payload.avatar_url)
    .fetch_one(&state.db)
    .await?;

    Ok(PlayerResponse::from(player))
}

pub async fn list_players(state: &AppState) -> AppResult<Vec<PlayerResponse>> {
    let players = sqlx::query_as::<_, Player>(
        "SELECT * FROM players ORDER BY created_at ASC",
    )
    .fetch_all(&state.db)
    .await?;

    Ok(players.into_iter().map(PlayerResponse::from).collect())
}

pub async fn get_player(state: &AppState, id: Uuid) -> AppResult<PlayerResponse> {
    let player = sqlx::query_as::<_, Player>("SELECT * FROM players WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Player {} not found", id)))?;

    Ok(PlayerResponse::from(player))
}

pub async fn update_player(
    state: &AppState,
    id: Uuid,
    payload: UpdatePlayerRequest,
) -> AppResult<PlayerResponse> {
    // Verify player exists first
    let existing = sqlx::query_as::<_, Player>("SELECT * FROM players WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Player {} not found", id)))?;

    let display_name = payload.display_name.unwrap_or(existing.display_name);
    // avatar_url: if key present use new value, otherwise keep existing
    let avatar_url = match payload.avatar_url {
        Some(url) => Some(url),
        None => existing.avatar_url,
    };

    let player = sqlx::query_as::<_, Player>(
        r#"
        UPDATE players
        SET display_name = $1, avatar_url = $2
        WHERE id = $3
        RETURNING *
        "#,
    )
    .bind(&display_name)
    .bind(&avatar_url)
    .bind(id)
    .fetch_one(&state.db)
    .await?;

    Ok(PlayerResponse::from(player))
}

pub async fn delete_player(state: &AppState, id: Uuid) -> AppResult<()> {
    // Verify player exists
    sqlx::query_as::<_, Player>("SELECT * FROM players WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Player {} not found", id)))?;

    // Check for existing sessions — decline delete if any exist
    let session_count = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM sessions WHERE winner_id = $1 OR loser_id = $1",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await?;

    if session_count > 0 {
        return Err(AppError::Conflict(
            "Cannot delete a player that has game sessions. Delete sessions first or deactivate the player instead.".to_string(),
        ));
    }

    sqlx::query("DELETE FROM players WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;

    Ok(())
}
