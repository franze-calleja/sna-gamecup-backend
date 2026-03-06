use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    models::user::User,
    state::AppState,
};

use super::schema::UserResponse;

pub async fn get_user_by_id(state: &AppState, id: Uuid) -> AppResult<UserResponse> {
    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("User {} not found", id)))?;

    Ok(UserResponse::from(user))
}
