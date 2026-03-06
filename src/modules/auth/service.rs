use crate::{
    error::{AppError, AppResult},
    models::user::User,
    modules::users::schema::UserResponse,
    state::AppState,
    utils::{jwt, password},
};

use super::schema::{AuthResponse, CreateUserRequest, LoginRequest};

pub async fn register_user(state: &AppState, payload: CreateUserRequest) -> AppResult<AuthResponse> {
    let existing = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM users WHERE email = $1",
    )
    .bind(&payload.email)
    .fetch_one(&state.db)
    .await?;

    if existing > 0 {
        return Err(AppError::Conflict(
            "A user with that email already exists".to_string(),
        ));
    }

    let password_hash = password::hash(&payload.password)
        .map_err(|e| AppError::InternalServerError(e.into()))?;

    let user = sqlx::query_as::<_, User>(
        r#"
        INSERT INTO users (id, username, email, password_hash)
        VALUES (gen_random_uuid(), $1, $2, $3)
        RETURNING *
        "#,
    )
    .bind(&payload.username)
    .bind(&payload.email)
    .bind(&password_hash)
    .fetch_one(&state.db)
    .await?;

    let token = jwt::sign(user.id, &state.config.jwt_secret, state.config.jwt_expiration_hours)
        .map_err(|e| AppError::Jwt(e.to_string()))?;

    Ok(AuthResponse {
        token,
        user: UserResponse::from(user),
    })
}

pub async fn login_user(state: &AppState, payload: LoginRequest) -> AppResult<AuthResponse> {
    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE email = $1")
        .bind(&payload.email)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Invalid credentials".to_string()))?;

    let valid = password::verify(&payload.password, &user.password_hash)
        .map_err(|e| AppError::InternalServerError(e.into()))?;

    if !valid {
        return Err(AppError::Unauthorized("Invalid credentials".to_string()));
    }

    let token = jwt::sign(user.id, &state.config.jwt_secret, state.config.jwt_expiration_hours)
        .map_err(|e| AppError::Jwt(e.to_string()))?;

    Ok(AuthResponse {
        token,
        user: UserResponse::from(user),
    })
}
