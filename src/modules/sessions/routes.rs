use axum::{
    extract::{Path, Query, State},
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
    schema::{
        CreateSessionRequest, ListSessionsQuery, PaginatedSessionsResponse, SessionResponse,
        UpdateSessionRequest,
    },
    service,
};

#[utoipa::path(
    post,
    path = "/api/v1/sessions",
    tag = "sessions",
    security(("bearer_auth" = [])),
    request_body = CreateSessionRequest,
    responses(
        (status = 201, description = "Session logged", body = SessionResponse),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "Game or player not found"),
        (status = 422, description = "Validation error"),
    )
)]
pub async fn create_session(
    State(state): State<AppState>,
    _auth: AuthUser,
    Json(payload): Json<CreateSessionRequest>,
) -> AppResult<impl IntoResponse> {
    payload.validate().map_err(|e| AppError::Validation(e.to_string()))?;
    let session = service::create_session(&state, payload).await?;
    Ok((StatusCode::CREATED, Json(session)))
}

#[utoipa::path(
    get,
    path = "/api/v1/sessions",
    tag = "sessions",
    params(ListSessionsQuery),
    responses(
        (status = 200, description = "Paginated list of sessions", body = PaginatedSessionsResponse),
    )
)]
pub async fn list_sessions(
    State(state): State<AppState>,
    Query(params): Query<ListSessionsQuery>,
) -> AppResult<Json<PaginatedSessionsResponse>> {
    let result = service::list_sessions(&state, params).await?;
    Ok(Json(result))
}

#[utoipa::path(
    get,
    path = "/api/v1/sessions/{id}",
    tag = "sessions",
    params(("id" = Uuid, Path, description = "Session UUID")),
    responses(
        (status = 200, description = "Session found", body = SessionResponse),
        (status = 404, description = "Session not found"),
    )
)]
pub async fn get_session(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<SessionResponse>> {
    let session = service::get_session(&state, id).await?;
    Ok(Json(session))
}

#[utoipa::path(
    patch,
    path = "/api/v1/sessions/{id}",
    tag = "sessions",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Session UUID")),
    request_body = UpdateSessionRequest,
    responses(
        (status = 200, description = "Session updated", body = SessionResponse),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "Session not found"),
        (status = 422, description = "Validation error"),
    )
)]
pub async fn update_session(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateSessionRequest>,
) -> AppResult<Json<SessionResponse>> {
    payload.validate().map_err(|e| AppError::Validation(e.to_string()))?;
    let session = service::update_session(&state, id, payload).await?;
    Ok(Json(session))
}

#[utoipa::path(
    delete,
    path = "/api/v1/sessions/{id}",
    tag = "sessions",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Session UUID")),
    responses(
        (status = 200, description = "Session deleted"),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "Session not found"),
    )
)]
pub async fn delete_session(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    service::delete_session(&state, id).await?;
    Ok(Json(json!({ "message": "Session deleted successfully" })))
}
