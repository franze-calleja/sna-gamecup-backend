use axum::{extract::State, Json};
use validator::Validate;

use crate::{
    error::{AppError, AppResult},
    state::AppState,
};

use super::{
    schema::{AuthResponse, CreateUserRequest, LoginRequest},
    service,
};

#[utoipa::path(
    post,
    path = "/api/v1/auth/register",
    tag = "auth",
    request_body = CreateUserRequest,
    responses(
        (status = 200, description = "Registration successful", body = AuthResponse),
        (status = 409, description = "Email already in use"),
        (status = 422, description = "Validation error"),
    )
)]
pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<CreateUserRequest>,
) -> AppResult<Json<AuthResponse>> {
    payload.validate().map_err(|e| AppError::Validation(e.to_string()))?;
    let response = service::register_user(&state, payload).await?;
    Ok(Json(response))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    tag = "auth",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login successful", body = AuthResponse),
        (status = 401, description = "Invalid credentials"),
    )
)]
pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> AppResult<Json<AuthResponse>> {
    let response = service::login_user(&state, payload).await?;
    Ok(Json(response))
}
