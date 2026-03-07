use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::Deserialize;
use serde_json::json;
use utoipa::IntoParams;
use uuid::Uuid;
use validator::Validate;

use crate::{
    error::{AppError, AppResult},
    middleware::auth::AuthUser,
    state::AppState,
};

use super::{
    schema::{CreateGameRequest, GameResponse},
    service,
};

#[derive(Debug, Deserialize, IntoParams)]
pub struct ListGamesQuery {
    /// Filter by category (e.g. Racing, Fighting, Puzzle)
    pub category: Option<String>,
}

#[utoipa::path(
    post,
    path = "/api/v1/games",
    tag = "games",
    security(("bearer_auth" = [])),
    request_body = CreateGameRequest,
    responses(
        (status = 201, description = "Game created", body = GameResponse),
        (status = 401, description = "Unauthorized"),
        (status = 409, description = "Game title already exists"),
        (status = 422, description = "Validation error"),
    )
)]
pub async fn create_game(
    State(state): State<AppState>,
    _auth: AuthUser,
    Json(payload): Json<CreateGameRequest>,
) -> AppResult<impl IntoResponse> {
    payload.validate().map_err(|e| AppError::Validation(e.to_string()))?;
    let game = service::create_game(&state, payload).await?;
    Ok((StatusCode::CREATED, Json(game)))
}

#[utoipa::path(
    get,
    path = "/api/v1/games",
    tag = "games",
    params(ListGamesQuery),
    responses(
        (status = 200, description = "List of games in the catalog", body = Vec<GameResponse>),
    )
)]
pub async fn list_games(
    State(state): State<AppState>,
    Query(params): Query<ListGamesQuery>,
) -> AppResult<Json<Vec<GameResponse>>> {
    let games = service::list_games(&state, params.category).await?;
    Ok(Json(games))
}

#[utoipa::path(
    get,
    path = "/api/v1/games/{id}",
    tag = "games",
    params(("id" = Uuid, Path, description = "Game UUID")),
    responses(
        (status = 200, description = "Game found", body = GameResponse),
        (status = 404, description = "Game not found"),
    )
)]
pub async fn get_game(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<GameResponse>> {
    let game = service::get_game(&state, id).await?;
    Ok(Json(game))
}

#[utoipa::path(
    delete,
    path = "/api/v1/games/{id}",
    tag = "games",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Game UUID")),
    responses(
        (status = 200, description = "Game deleted"),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "Game not found"),
        (status = 409, description = "Game has recorded sessions"),
    )
)]
pub async fn delete_game(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    service::delete_game(&state, id).await?;
    Ok(Json(json!({ "message": "Game deleted successfully" })))
}
