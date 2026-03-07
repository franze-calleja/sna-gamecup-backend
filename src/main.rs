use std::net::SocketAddr;
use std::time::Duration;

use axum::{
    http::{Method},
    Router,
};
use tower_http::{
    cors::{Any, CorsLayer},
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    timeout::TimeoutLayer,
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

mod config;
mod db;
mod error;
mod middleware;
mod models;
mod modules;
mod state;
mod utils;

use config::Config;
use state::AppState;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(
    paths(
        modules::health::routes::health_check,
        modules::auth::routes::register,
        modules::auth::routes::login,
        modules::users::routes::get_me,
        modules::users::routes::get_user_by_id,
        modules::players::routes::create_player,
        modules::players::routes::list_players,
        modules::players::routes::get_player,
        modules::players::routes::update_player,
        modules::players::routes::delete_player,
        modules::games::routes::create_game,
        modules::games::routes::list_games,
        modules::games::routes::get_game,
        modules::games::routes::delete_game,
        modules::sessions::routes::create_session,
        modules::sessions::routes::list_sessions,
        modules::sessions::routes::get_session,
        modules::sessions::routes::update_session,
        modules::sessions::routes::delete_session,
        modules::stats::routes::get_monthly_stats,
        modules::stats::routes::get_yearly_stats,
        modules::stats::routes::get_game_stats,
        modules::stats::routes::get_activity,
        modules::quotes::routes::get_active_quote,
        modules::quotes::routes::set_active_quote,
        modules::quotes::routes::delete_active_quote,
    ),
    components(schemas(
        modules::users::schema::UserResponse,
        modules::auth::schema::CreateUserRequest,
        modules::auth::schema::LoginRequest,
        modules::auth::schema::AuthResponse,
        modules::players::schema::PlayerResponse,
        modules::players::schema::CreatePlayerRequest,
        modules::players::schema::UpdatePlayerRequest,
        modules::games::schema::GameResponse,
        modules::games::schema::CreateGameRequest,
        modules::sessions::schema::SessionResponse,
        modules::sessions::schema::PaginatedSessionsResponse,
        modules::sessions::schema::CreateSessionRequest,
        modules::sessions::schema::UpdateSessionRequest,
        modules::sessions::schema::GameInSession,
        modules::sessions::schema::PlayerInSession,
        modules::stats::schema::MonthlyStatsResponse,
        modules::stats::schema::PlayerMonthlyStanding,
        modules::stats::schema::YearlyStatsResponse,
        modules::stats::schema::MonthlyCrown,
        modules::stats::schema::YearlyPlayerStanding,
        modules::stats::schema::GameStatsEntry,
        modules::stats::schema::PlayerGameStat,
        modules::stats::schema::GameRef,
        modules::stats::schema::PlayerRef,
        modules::stats::schema::ActivityEntry,
        modules::quotes::schema::QuoteResponse,
        modules::quotes::schema::SetQuoteRequest,
    )),
    tags(
        (name = "health", description = "Health check"),
        (name = "auth", description = "Registration and login"),
        (name = "users", description = "User profile endpoints"),
        (name = "players", description = "Competing player management"),
        (name = "games", description = "Game catalog"),
        (name = "sessions", description = "Game result log"),
        (name = "stats", description = "Aggregated scoreboard and statistics"),
        (name = "quotes", description = "Monthly leader trash-talk quote board"),
    ),
    modifiers(&SecurityAddon),
    info(title = "SNA Game Cup API", version = "1.0.0"),
)]
struct ApiDoc;

struct SecurityAddon;

impl utoipa::Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                utoipa::openapi::security::SecurityScheme::Http(
                    utoipa::openapi::security::HttpBuilder::new()
                        .scheme(utoipa::openapi::security::HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .build(),
                ),
            );
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // ── Tracing ──────────────────────────────────────────────────────────────
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,tower_http=debug".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    // ── Configuration ────────────────────────────────────────────────────────
    let config = Config::load()?;
    tracing::info!("Starting sna-game-cup-backend on port {}", config.port);

    // ── Database ─────────────────────────────────────────────────────────────
    let pool = db::init_pool(&config.database_url).await?;

    // ── Application State ────────────────────────────────────────────────────
    let state = AppState::new(pool, config.clone());

    // ── CORS ─────────────────────────────────────────────────────────────────
    let cors = CorsLayer::new()
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::PATCH,
        ])
        .allow_headers(Any)
        .allow_origin(Any);

    // ── Router ───────────────────────────────────────────────────────────────
    let app = Router::new()
        .nest("/api/v1", modules::api_router())
        .with_state(state)
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .layer(
            tower::ServiceBuilder::new()
                .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
                .layer(TraceLayer::new_for_http())
                .layer(PropagateRequestIdLayer::x_request_id())
                .layer(TimeoutLayer::new(Duration::from_secs(30)))
                .layer(cors),
        );

    // ── Bind & Serve ─────────────────────────────────────────────────────────
    let addr: SocketAddr = format!("{}:{}", config.host, config.port).parse()?;
    tracing::info!("Listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
