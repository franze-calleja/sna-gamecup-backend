# GitHub Copilot Instructions — SNA Game Cup Backend

## Project Overview

**SNA Game Cup** is a digital Hall of Fame / scoreboard for two players tracking head-to-head game results.
The backend provides a private REST API consumed by a frontend. An admin area allows managing players, logging game sessions, editing history, and controlling the scoreboard. The public view exposes aggregated stats (monthly dashboard, yearly champion board, recent activity).

**Tech stack:** Rust · Axum 0.8 · SQLx 0.8 · PostgreSQL · Tokio · JWT (jsonwebtoken) · Argon2id · utoipa/Swagger UI · Docker + Docker Compose

---

## Architecture: Module-per-Feature (Vertical Slice)

Every domain area lives as a self-contained module under `src/modules/`. Do **not** group code by technical role (all routes together, all services together). Group by **feature**.

```
src/
├── modules/
│   ├── mod.rs              ← api_router(): registers all feature routers
│   ├── <feature>/
│   │   ├── mod.rs          ← router(): declares HTTP routes for this feature
│   │   ├── routes.rs       ← thin Axum handlers (HTTP concerns only)
│   │   ├── service.rs      ← business logic (no Axum types, pure async fns)
│   │   └── schema.rs       ← request/response structs (Serialize, Deserialize, ToSchema, Validate)
│   │
│   ├── auth/               ← registration, login, JWT issuance
│   ├── users/              ← user profiles
│   ├── health/             ← liveness probe
│   └── <future modules>/   ← players, sessions, games, stats, quotes ...
│
├── models/                 ← raw DB row structs ONLY (derive FromRow)
│   └── user.rs             ← User { id, username, email, password_hash, ... }
├── middleware/
│   └── auth.rs             ← AuthUser extractor (JWT bearer validation)
├── utils/
│   ├── jwt.rs              ← sign() / verify()
│   └── password.rs         ← hash() / verify() using Argon2id
├── config.rs               ← Config::load() from environment variables
├── db.rs                   ← PgPool init + sqlx::migrate!() auto-run
├── error.rs                ← AppError enum + IntoResponse impl
├── state.rs                ← AppState { db: PgPool, config: Arc<Config> }
└── main.rs                 ← tracing, config, pool, router, middleware layers, bind
```

### Adding a new feature module

1. Create `src/modules/<feature>/` with `mod.rs`, `routes.rs`, `service.rs`, `schema.rs`.
2. Add `pub mod <feature>;` in `src/modules/mod.rs`.
3. Add `.nest("/<feature>", <feature>::router())` in `api_router()` in `src/modules/mod.rs`.
4. Add `pub mod <feature>` to the `src/modules/mod.rs` list.
5. Register new schemas and handler paths in the `#[derive(OpenApi)]` block in `src/main.rs`.

---

## Planned Domain Modules

| Module | Responsibility |
|---|---|
| `auth` | Register, login, JWT issuance ✅ |
| `users` | User profile read ✅ |
| `health` | Liveness probe ✅ |
| `players` | CRUD for the two (or more) competing players |
| `games` | Catalog of game titles (name, category) |
| `sessions` | Individual game result logs (date, game, winner, points) |
| `stats` | Aggregated monthly scores, yearly champion, per-game breakdown |
| `quotes` | Optional trash-talk quote board per month leader |

---

## Coding Conventions

### Handlers (`routes.rs`) — HTTP layer only

Handlers must be thin. They:
- Extract inputs via Axum extractors (`State`, `Json`, `Path`, `AuthUser`)
- Run input validation (`payload.validate()`)
- Delegate all logic to the service layer
- Return `AppResult<Json<ResponseType>>`

```rust
pub async fn create_session(
    State(state): State<AppState>,
    _auth: AuthUser,
    Json(payload): Json<CreateSessionRequest>,
) -> AppResult<Json<SessionResponse>> {
    payload.validate().map_err(|e| AppError::Validation(e.to_string()))?;
    let session = service::create_session(&state, payload).await?;
    Ok(Json(session))
}
```

### Services (`service.rs`) — business logic only

Service functions:
- Accept `&AppState` as first argument (not `State<AppState>` — no Axum types)
- Contain all DB queries and business rules
- Return `AppResult<T>` where T is the module's own schema type
- Are independently unit-testable without HTTP machinery

```rust
pub async fn create_session(state: &AppState, payload: CreateSessionRequest) -> AppResult<SessionResponse> {
    // validation, DB writes, aggregation
}
```

### Schemas (`schema.rs`) — request and response types

- Request structs: `#[derive(Debug, Deserialize, Validate, ToSchema)]`
- Response structs: `#[derive(Debug, Serialize, ToSchema)]`
- Implement `From<DbModel>` for response types (never return raw DB structs from handlers)
- Keep `ToSchema` on all public-facing types for Swagger

```rust
#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateSessionRequest {
    pub player_id: Uuid,
    pub game_id: Uuid,
    #[validate(range(min = 0))]
    pub points: i32,
    pub played_at: DateTime<Utc>,
}
```

### DB Models (`models/`) — raw DB structs only

- Only `#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]`
- No validation attributes, no ToSchema, no business methods
- Used exclusively in service layers via `sqlx::query_as::<_, ModelType>()`

### Error handling

- Always return `AppResult<T>` (alias for `Result<T, AppError>`)
- Use the `?` operator to propagate errors — never use `unwrap()` in application code
- Add new variants to `AppError` in `src/error.rs` as needed
- `AppError::Database` is auto-converted from `sqlx::Error` (via `#[from]`) — no `.map_err` needed for DB calls
- Use `AppError::NotFound`, `AppError::Unauthorized`, `AppError::Conflict`, `AppError::Validation` for business errors

### Authentication

- Protected routes must include `_auth: AuthUser` as a handler parameter
- `AuthUser` automatically validates the `Authorization: Bearer <token>` header
- Access the authenticated user's UUID via `auth.user_id`
- Admin-only routes should verify the user has an admin role (implement a separate `AdminUser` extractor when roles are added)

### Migrations

- Migration files live in `migrations/` as plain `.sql` files
- Create with: `sqlx migrate add <name>` (e.g., `sqlx migrate add create_sessions_table`)
- Migrations run **automatically** at app startup via `sqlx::migrate!()` in `db.rs`
- Never modify an already-applied migration; create a new one instead

### OpenAPI / Swagger

- Every public handler must have a `#[utoipa::path(...)]` annotation in `routes.rs`
- Every request/response struct in `schema.rs` must derive `ToSchema`
- Register new paths and schemas in the `#[derive(OpenApi)]` block in `src/main.rs`
- Swagger UI is served at `GET /docs`
- Protected endpoints must declare `security(("bearer_auth" = []))` in their annotation

---

## Environment Variables

| Variable | Description | Example |
|---|---|---|
| `DATABASE_URL` | Full PostgreSQL connection string | `postgres://user:pass@postgres:5432/sna` |
| `HOST` | Bind address | `0.0.0.0` |
| `PORT` | Bind port | `8000` |
| `JWT_SECRET` | Secret key for signing JWTs | 32+ random characters |
| `JWT_EXPIRATION_HOURS` | JWT lifetime in hours | `24` |
| `APP_ENV` | `development` or `production` | `development` |

Copy `.env.example` to `.env` and fill in real values. Never commit `.env`.

---

## Commands Reference

```bash
# Development
cargo run                          # compile + start server (migrations run on boot)
cargo watch -x run                 # auto-restart on file change

# Quality
cargo check                        # fast type-check without building
cargo clippy                       # linter
cargo fmt                          # auto-format
cargo test                         # run tests

# Migrations
sqlx migrate add <name>            # create a new migration file
sqlx migrate run                   # apply pending migrations manually
sqlx migrate info                  # show migration status

# Docker
docker compose up --build          # build image + start all services
docker compose up -d               # start in background
docker compose logs -f app         # follow app logs
docker compose down                # stop services
docker compose down -v             # stop + wipe database volume
docker compose exec postgres psql -U user -d sna   # open psql shell
```

---

## Key Patterns & Rules

1. **No `unwrap()` in application code.** Use `?`, `.map_err()`, or `.ok_or_else()`.
2. **No raw DB structs in HTTP responses.** Always convert via `From<DbModel>` into a schema type.
3. **No business logic in handlers.** Handlers validate input and call service functions — nothing more.
4. **`Arc<Config>` is shared read-only state.** Never mutate config at runtime.
5. **`PgPool` is clone-safe.** Pass it by reference in services (`&state.db`), never move it.
6. **Passwords are always Argon2id.** Use `utils::password::hash()` and `utils::password::verify()` — never store plaintext or use a weaker algorithm.
7. **JWTs are short-lived.** Default 24 hours. The `sub` claim holds the user's UUID.
8. **Parameterized queries only.** Never interpolate user input into SQL strings. Always use `.bind()`.
9. **`tracing::` for all logging.** Use `tracing::info!`, `tracing::warn!`, `tracing::error!` — never `println!` in production code.
10. **One migration per structural change.** Additive changes (new table, new column) are safe. Destructive changes (drop column, rename) require careful migration ordering.

---

## Security Notes

- `.env` is gitignored. Secrets are never committed.
- All admin endpoints must require authentication via `AuthUser` extractor.
- CORS is currently open (`allow_origin(Any)`) — restrict to the frontend's origin before going to production.
- Rate limiting should be added (via `tower_governor` or similar) before exposing auth endpoints publicly.
- The Swagger UI at `/docs` should be disabled or access-restricted in production.
