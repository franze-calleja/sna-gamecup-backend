use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    models::game::Game,
    state::AppState,
};

use super::schema::{CreateGameRequest, GameResponse};

pub async fn create_game(
    state: &AppState,
    payload: CreateGameRequest,
) -> AppResult<GameResponse> {
    let game = sqlx::query_as::<_, Game>(
        r#"
        INSERT INTO games (title, category)
        VALUES ($1, $2)
        RETURNING *
        "#,
    )
    .bind(&payload.title)
    .bind(&payload.category)
    .fetch_one(&state.db)
    .await
    .map_err(|e| match e {
        sqlx::Error::Database(ref db_err)
            if db_err.constraint() == Some("games_title_unique") =>
        {
            AppError::Conflict(format!(
                "A game with the title '{}' already exists",
                payload.title
            ))
        }
        _ => AppError::Database(e),
    })?;

    Ok(GameResponse::from(game))
}

pub async fn list_games(
    state: &AppState,
    category: Option<String>,
) -> AppResult<Vec<GameResponse>> {
    let games = sqlx::query_as::<_, Game>(
        "SELECT * FROM games WHERE ($1::text IS NULL OR category = $1) ORDER BY title ASC",
    )
    .bind(category)
    .fetch_all(&state.db)
    .await?;

    Ok(games.into_iter().map(GameResponse::from).collect())
}

pub async fn get_game(state: &AppState, id: Uuid) -> AppResult<GameResponse> {
    let game = sqlx::query_as::<_, Game>("SELECT * FROM games WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Game {} not found", id)))?;

    Ok(GameResponse::from(game))
}

pub async fn delete_game(state: &AppState, id: Uuid) -> AppResult<()> {
    sqlx::query_as::<_, Game>("SELECT * FROM games WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Game {} not found", id)))?;

    let session_count =
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM sessions WHERE game_id = $1")
            .bind(id)
            .fetch_one(&state.db)
            .await?;

    if session_count > 0 {
        return Err(AppError::Conflict(
            "Cannot delete a game that has recorded sessions. Delete the sessions first."
                .to_string(),
        ));
    }

    sqlx::query("DELETE FROM games WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;

    Ok(())
}
