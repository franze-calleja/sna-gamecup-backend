use axum::{extract::State, response::IntoResponse, Json};
use serde_json::json;
use validator::Validate;

use crate::{
    error::{AppError, AppResult},
    middleware::auth::AuthUser,
    state::AppState,
};

use super::{
    schema::{QuoteResponse, SetQuoteRequest},
    service,
};

#[utoipa::path(
    get,
    path = "/api/v1/quotes/active",
    tag = "quotes",
    responses(
        (status = 200, description = "Current active quote, or null if none set", body = Option<QuoteResponse>),
    )
)]
pub async fn get_active_quote(
    State(state): State<AppState>,
) -> AppResult<Json<Option<QuoteResponse>>> {
    let quote = service::get_active_quote(&state).await?;
    Ok(Json(quote))
}

#[utoipa::path(
    put,
    path = "/api/v1/quotes/active",
    tag = "quotes",
    security(("bearer_auth" = [])),
    request_body = SetQuoteRequest,
    responses(
        (status = 200, description = "New active quote", body = QuoteResponse),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Player is not the current monthly leader"),
        (status = 404, description = "Player not found"),
        (status = 422, description = "Validation error"),
    )
)]
pub async fn set_active_quote(
    State(state): State<AppState>,
    _auth: AuthUser,
    Json(payload): Json<SetQuoteRequest>,
) -> AppResult<Json<QuoteResponse>> {
    payload.validate().map_err(|e| AppError::Validation(e.to_string()))?;
    let quote = service::set_active_quote(&state, payload).await?;
    Ok(Json(quote))
}

#[utoipa::path(
    delete,
    path = "/api/v1/quotes/active",
    tag = "quotes",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Quote cleared"),
        (status = 401, description = "Unauthorized"),
    )
)]
pub async fn delete_active_quote(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> AppResult<impl IntoResponse> {
    service::delete_active_quote(&state).await?;
    Ok(Json(json!({ "message": "Quote cleared" })))
}
