use axum::{extract::{Query, State}, Json};

use crate::{error::AppResult, state::AppState};

use super::{
    schema::{
        ActivityEntry, ActivityQuery, GameStatsEntry, GameStatsQuery, MonthlyStatsQuery,
        MonthlyStatsResponse, YearlyStatsQuery, YearlyStatsResponse,
    },
    service,
};

#[utoipa::path(
    get,
    path = "/api/v1/stats/monthly",
    tag = "stats",
    params(MonthlyStatsQuery),
    responses(
        (status = 200, description = "Monthly scoreboard", body = MonthlyStatsResponse),
    )
)]
pub async fn get_monthly_stats(
    State(state): State<AppState>,
    Query(params): Query<MonthlyStatsQuery>,
) -> AppResult<Json<MonthlyStatsResponse>> {
    let stats = service::get_monthly_stats(&state, params).await?;
    Ok(Json(stats))
}

#[utoipa::path(
    get,
    path = "/api/v1/stats/yearly",
    tag = "stats",
    params(YearlyStatsQuery),
    responses(
        (status = 200, description = "Yearly champion board", body = YearlyStatsResponse),
    )
)]
pub async fn get_yearly_stats(
    State(state): State<AppState>,
    Query(params): Query<YearlyStatsQuery>,
) -> AppResult<Json<YearlyStatsResponse>> {
    let stats = service::get_yearly_stats(&state, params).await?;
    Ok(Json(stats))
}

#[utoipa::path(
    get,
    path = "/api/v1/stats/games",
    tag = "stats",
    params(GameStatsQuery),
    responses(
        (status = 200, description = "Per-game breakdown", body = Vec<GameStatsEntry>),
    )
)]
pub async fn get_game_stats(
    State(state): State<AppState>,
    Query(params): Query<GameStatsQuery>,
) -> AppResult<Json<Vec<GameStatsEntry>>> {
    let stats = service::get_game_stats(&state, params).await?;
    Ok(Json(stats))
}

#[utoipa::path(
    get,
    path = "/api/v1/stats/activity",
    tag = "stats",
    params(ActivityQuery),
    responses(
        (status = 200, description = "Recent activity log", body = Vec<ActivityEntry>),
    )
)]
pub async fn get_activity(
    State(state): State<AppState>,
    Query(params): Query<ActivityQuery>,
) -> AppResult<Json<Vec<ActivityEntry>>> {
    let entries = service::get_activity(&state, params).await?;
    Ok(Json(entries))
}
