use anyhow::Result;
use sqlx::{
    postgres::{PgConnectOptions, PgPoolOptions, PgSslMode},
    PgPool,
};
use std::time::Duration;

/// Initialize the PostgreSQL connection pool and run pending migrations.
pub async fn init_pool(database_url: &str) -> Result<PgPool> {
    // Parse the URL, then force TLS preferred so both Railway (requires SSL)
    // and local Docker (no SSL) work without changing the URL.
    let connect_options = database_url
        .parse::<PgConnectOptions>()?
        .ssl_mode(PgSslMode::Prefer);

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .min_connections(1)
        .acquire_timeout(Duration::from_secs(30))
        .idle_timeout(Duration::from_secs(600))
        .connect_with(connect_options)
        .await?;

    // Run pending migrations automatically at startup
    sqlx::migrate!("./migrations").run(&pool).await?;
    tracing::info!("Database migrations applied successfully");

    Ok(pool)
}
