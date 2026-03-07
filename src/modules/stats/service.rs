use chrono::{Datelike, Duration, Utc};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{error::AppResult, state::AppState};

use super::schema::{
    ActivityEntry, ActivityQuery, GameRef, GameStatsEntry, GameStatsQuery, MonthlyCrown,
    MonthlyStatsQuery, MonthlyStatsResponse, PlayerGameStat, PlayerMonthlyStanding, PlayerRef,
    YearlyPlayerStanding, YearlyStatsQuery, YearlyStatsResponse,
};

fn month_name(month: u32) -> String {
    match month {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        12 => "December",
        _ => "Unknown",
    }
    .to_string()
}

// ── Monthly stats ─────────────────────────────────────────────────────────────

#[derive(FromRow)]
struct MonthlyRow {
    player_id: Uuid,
    display_name: String,
    wins: i64,
    losses: i64,
    total_points: i64,
}

pub async fn get_monthly_stats(
    state: &AppState,
    query: MonthlyStatsQuery,
) -> AppResult<MonthlyStatsResponse> {
    let now = Utc::now();
    let year = query.year.unwrap_or_else(|| now.year());
    let month = query.month.unwrap_or_else(|| now.month());

    let rows = sqlx::query_as::<_, MonthlyRow>(
        r#"
        SELECT
            p.id AS player_id,
            p.display_name,
            COUNT(CASE WHEN s.winner_id = p.id THEN 1 END) AS wins,
            COUNT(CASE WHEN s.loser_id  = p.id THEN 1 END) AS losses,
            COALESCE(SUM(CASE WHEN s.winner_id = p.id THEN s.winner_points
                              WHEN s.loser_id  = p.id THEN s.loser_points
                         END), 0) AS total_points
        FROM players p
        LEFT JOIN sessions s ON (s.winner_id = p.id OR s.loser_id = p.id)
            AND EXTRACT(YEAR  FROM s.played_at) = $1
            AND EXTRACT(MONTH FROM s.played_at) = $2
        WHERE p.is_active = TRUE
        GROUP BY p.id, p.display_name
        ORDER BY wins DESC, total_points DESC
        "#,
    )
    .bind(year)
    .bind(month as i32)
    .fetch_all(&state.db)
    .await?;

    let total_sessions = sqlx::query_scalar::<_, i64>(
        r#"
        SELECT COUNT(*)
        FROM sessions
        WHERE EXTRACT(YEAR  FROM played_at) = $1
          AND EXTRACT(MONTH FROM played_at) = $2
        "#,
    )
    .bind(year)
    .bind(month as i32)
    .fetch_one(&state.db)
    .await?;

    let standings: Vec<PlayerMonthlyStanding> = rows
        .iter()
        .map(|r| {
            let total = r.wins + r.losses;
            let win_rate = if total > 0 { r.wins as f64 / total as f64 } else { 0.0 };
            PlayerMonthlyStanding {
                player: PlayerRef { id: r.player_id, display_name: r.display_name.clone() },
                wins: r.wins,
                losses: r.losses,
                total_points: r.total_points,
                win_rate: (win_rate * 100.0).round() / 100.0,
            }
        })
        .collect();

    let leader = standings.first().filter(|s| s.wins > 0).map(|s| PlayerRef {
        id: s.player.id,
        display_name: s.player.display_name.clone(),
    });

    Ok(MonthlyStatsResponse {
        year,
        month,
        month_name: month_name(month),
        standings,
        total_sessions,
        leader,
    })
}

// ── Yearly stats ──────────────────────────────────────────────────────────────

#[derive(FromRow)]
struct MonthlyCrownRow {
    month: i32,
    player_id: Uuid,
    display_name: String,
    wins: i64,
    total_sessions: i64,
}

pub async fn get_yearly_stats(
    state: &AppState,
    query: YearlyStatsQuery,
) -> AppResult<YearlyStatsResponse> {
    let now = Utc::now();
    let year = query.year.unwrap_or_else(|| now.year());

    // Per-month winner: player with most wins that month (wins > 0)
    let crown_rows = sqlx::query_as::<_, MonthlyCrownRow>(
        r#"
        WITH monthly_wins AS (
            SELECT
                EXTRACT(MONTH FROM s.played_at)::int AS month,
                p.id   AS player_id,
                p.display_name,
                COUNT(CASE WHEN s.winner_id = p.id THEN 1 END) AS wins,
                COUNT(*) / 2 AS total_sessions
            FROM players p
            JOIN sessions s ON (s.winner_id = p.id OR s.loser_id = p.id)
            WHERE EXTRACT(YEAR FROM s.played_at) = $1
              AND p.is_active = TRUE
            GROUP BY EXTRACT(MONTH FROM s.played_at), p.id, p.display_name
        ),
        ranked AS (
            SELECT *, RANK() OVER (PARTITION BY month ORDER BY wins DESC) AS rnk
            FROM monthly_wins
            WHERE wins > 0
        )
        SELECT month, player_id, display_name, wins, total_sessions
        FROM ranked
        WHERE rnk = 1
        ORDER BY month
        "#,
    )
    .bind(year)
    .fetch_all(&state.db)
    .await?;

    let current_month = now.month() as i32;

    let monthly_crowns: Vec<MonthlyCrown> = (1..=12)
        .map(|m| {
            if m > current_month && year == now.year() {
                // Future month — no data
                MonthlyCrown {
                    month: m as u32,
                    month_name: month_name(m as u32),
                    winner: None,
                    wins: None,
                    total_sessions: None,
                    note: Some("Month not started".to_string()),
                }
            } else if let Some(row) = crown_rows.iter().find(|r| r.month == m) {
                MonthlyCrown {
                    month: m as u32,
                    month_name: month_name(m as u32),
                    winner: Some(PlayerRef {
                        id: row.player_id,
                        display_name: row.display_name.clone(),
                    }),
                    wins: Some(row.wins),
                    total_sessions: Some(row.total_sessions),
                    note: if m == current_month && year == now.year() {
                        Some("Month in progress".to_string())
                    } else {
                        None
                    },
                }
            } else {
                MonthlyCrown {
                    month: m as u32,
                    month_name: month_name(m as u32),
                    winner: None,
                    wins: None,
                    total_sessions: None,
                    note: Some(if m == current_month && year == now.year() {
                        "Month in progress".to_string()
                    } else {
                        "No sessions recorded".to_string()
                    }),
                }
            }
        })
        .collect();

    // Yearly standings: total wins + crowns count
    #[derive(FromRow)]
    struct YearlyStandingRow {
        player_id: Uuid,
        display_name: String,
        total_wins: i64,
        total_sessions: i64,
    }

    let standing_rows = sqlx::query_as::<_, YearlyStandingRow>(
        r#"
        SELECT
            p.id AS player_id,
            p.display_name,
            COUNT(CASE WHEN s.winner_id = p.id THEN 1 END) AS total_wins,
            COUNT(CASE WHEN s.winner_id = p.id OR s.loser_id = p.id THEN 1 END) AS total_sessions
        FROM players p
        LEFT JOIN sessions s ON (s.winner_id = p.id OR s.loser_id = p.id)
            AND EXTRACT(YEAR FROM s.played_at) = $1
        WHERE p.is_active = TRUE
        GROUP BY p.id, p.display_name
        ORDER BY total_wins DESC
        "#,
    )
    .bind(year)
    .fetch_all(&state.db)
    .await?;

    // Count monthly crowns per player from the crown_rows we already have
    let yearly_standings: Vec<YearlyPlayerStanding> = standing_rows
        .iter()
        .map(|r| {
            let crowns = crown_rows.iter().filter(|c| c.player_id == r.player_id).count() as i64;
            YearlyPlayerStanding {
                player: PlayerRef {
                    id: r.player_id,
                    display_name: r.display_name.clone(),
                },
                monthly_crowns_won: crowns,
                total_wins: r.total_wins,
                total_sessions: r.total_sessions,
            }
        })
        .collect();

    let current_yearly_leader = yearly_standings
        .first()
        .filter(|s| s.total_wins > 0)
        .map(|s| PlayerRef {
            id: s.player.id,
            display_name: s.player.display_name.clone(),
        });

    Ok(YearlyStatsResponse {
        year,
        monthly_crowns,
        yearly_standings,
        current_yearly_leader,
    })
}

// ── Game stats ────────────────────────────────────────────────────────────────

#[derive(FromRow)]
struct GameStatRow {
    game_id: Uuid,
    game_title: String,
    game_category: Option<String>,
    total_sessions: i64,
    player_id: Uuid,
    display_name: String,
    wins: i64,
    losses: i64,
}

pub async fn get_game_stats(
    state: &AppState,
    query: GameStatsQuery,
) -> AppResult<Vec<GameStatsEntry>> {
    let rows = sqlx::query_as::<_, GameStatRow>(
        r#"
        SELECT
            g.id   AS game_id,
            g.title AS game_title,
            g.category AS game_category,
            COUNT(DISTINCT s.id) AS total_sessions,
            p.id   AS player_id,
            p.display_name,
            COUNT(CASE WHEN s.winner_id = p.id THEN 1 END) AS wins,
            COUNT(CASE WHEN s.loser_id  = p.id THEN 1 END) AS losses
        FROM games g
        JOIN sessions s ON s.game_id = g.id
        JOIN players  p ON (p.id = s.winner_id OR p.id = s.loser_id)
        WHERE ($1::uuid IS NULL OR p.id = $1)
          AND p.is_active = TRUE
        GROUP BY g.id, g.title, g.category, p.id, p.display_name
        ORDER BY g.title, wins DESC
        "#,
    )
    .bind(query.player_id)
    .fetch_all(&state.db)
    .await?;

    // Group by game
    let mut entries: Vec<GameStatsEntry> = Vec::new();
    for row in rows {
        let total = row.wins + row.losses;
        let win_rate = if total > 0 { row.wins as f64 / total as f64 } else { 0.0 };
        let stat = PlayerGameStat {
            player: PlayerRef { id: row.player_id, display_name: row.display_name.clone() },
            wins: row.wins,
            losses: row.losses,
            win_rate: (win_rate * 100.0).round() / 100.0,
        };

        if let Some(entry) = entries.iter_mut().find(|e| e.game.id == row.game_id) {
            entry.player_stats.push(stat);
        } else {
            entries.push(GameStatsEntry {
                game: GameRef {
                    id: row.game_id,
                    title: row.game_title,
                    category: row.game_category,
                },
                total_sessions: row.total_sessions,
                player_stats: vec![stat],
            });
        }
    }

    Ok(entries)
}

// ── Activity feed ─────────────────────────────────────────────────────────────

#[derive(FromRow)]
struct ActivityRow {
    session_id: Uuid,
    game_title: String,
    winner_name: String,
    winner_points: i32,
    played_at: chrono::DateTime<Utc>,
}

pub async fn get_activity(
    state: &AppState,
    query: ActivityQuery,
) -> AppResult<Vec<ActivityEntry>> {
    let limit = query.limit.unwrap_or(10).min(50).max(1);

    let rows = sqlx::query_as::<_, ActivityRow>(
        r#"
        SELECT
            s.id           AS session_id,
            g.title        AS game_title,
            w.display_name AS winner_name,
            s.winner_points,
            s.played_at
        FROM sessions s
        JOIN games   g ON s.game_id   = g.id
        JOIN players w ON s.winner_id = w.id
        ORDER BY s.played_at DESC
        LIMIT $1
        "#,
    )
    .bind(limit)
    .fetch_all(&state.db)
    .await?;

    let now = Utc::now();
    let entries = rows
        .into_iter()
        .map(|r| {
            let diff = now.signed_duration_since(r.played_at);
            let relative_time = if diff < Duration::minutes(1) {
                "just now".to_string()
            } else if diff < Duration::hours(1) {
                let m = diff.num_minutes();
                format!("{} minute{} ago", m, if m == 1 { "" } else { "s" })
            } else if diff < Duration::hours(24) {
                let h = diff.num_hours();
                format!("{} hour{} ago", h, if h == 1 { "" } else { "s" })
            } else {
                let d = diff.num_days();
                format!("{} day{} ago", d, if d == 1 { "" } else { "s" })
            };

            ActivityEntry {
                session_id: r.session_id,
                game_title: r.game_title,
                winner_name: r.winner_name,
                winner_points: r.winner_points,
                played_at: r.played_at,
                relative_time,
            }
        })
        .collect();

    Ok(entries)
}
