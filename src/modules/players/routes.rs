use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde_json::json;
use uuid::Uuid;
use validator::Validate;

use crate::{
    error::{AppError, AppResult},
    middleware::auth::AuthUser,
    state::AppState,
};

use super::{
    schema::{CreatePlayerRequest, PlayerResponse, UpdatePlayerRequest},
    service,
};

#[utoipa::path(
    post,
    path = "/api/v1/players",
    tag = "players",
    security(("bearer_auth" = [])),
    request_body = CreatePlayerRequest,
    responses(
        (status = 201, description = "Player created", body = PlayerResponse),
        (status = 401, description = "Unauthorized"),
        (status = 422, description = "Validation error"),
    )
)]
pub async fn create_player(
    State(state): State<AppState>,
    _auth: AuthUser,
    Json(payload): Json<CreatePlayerRequest>,
) -> AppResult<impl IntoResponse> {
    payload.validate().map_err(|e| AppError::Validation(e.to_string()))?;
    let player = service::create_player(&state, payload).await?;
    Ok((StatusCode::CREATED, Json(player)))
}

#[utoipa::path(
    get,
    path = "/api/v1/players",
    tag = "players",
    responses(
        (status = 200, description = "List of all players", body = Vec<PlayerResponse>),
    )
)]
pub async fn list_players(
    State(state): State<AppState>,
) -> AppResult<Json<Vec<PlayerResponse>>> {
    let players = service::list_players(&state).await?;
    Ok(Json(players))
}

#[utoipa::path(
    get,
    path = "/api/v1/players/{id}",
    tag = "players",
    params(("id" = Uuid, Path, description = "Player UUID")),
    responses(
        (status = 200, description = "Player found", body = PlayerResponse),
        (status = 404, description = "Player not found"),
    )
)]
pub async fn get_player(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<PlayerResponse>> {
    let player = service::get_player(&state, id).await?;
    Ok(Json(player))
}

#[utoipa::path(
    patch,
    path = "/api/v1/players/{id}",
    tag = "players",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Player UUID")),
    request_body = UpdatePlayerRequest,
    responses(
        (status = 200, description = "Player updated", body = PlayerResponse),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "Player not found"),
        (status = 422, description = "Validation error"),
    )
)]
pub async fn update_player(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdatePlayerRequest>,
) -> AppResult<Json<PlayerResponse>> {
    payload.validate().map_err(|e| AppError::Validation(e.to_string()))?;
    let player = service::update_player(&state, id, payload).await?;
    Ok(Json(player))
}

#[utoipa::path(
    delete,
    path = "/api/v1/players/{id}",
    tag = "players",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Player UUID")),
    responses(
        (status = 200, description = "Player deleted"),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "Player not found"),
        (status = 409, description = "Player has active sessions"),
    )
)]
pub async fn delete_player(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    service::delete_player(&state, id).await?;
    Ok(Json(json!({ "message": "Player deleted successfully" })))
}
