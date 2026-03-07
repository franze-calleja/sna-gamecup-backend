# SNA Game Cup — API Contracts

**Base URL:** `http://localhost:8000/api/v1` (development)  
**Interactive docs:** `http://localhost:8000/docs` (Swagger UI)  
**Content-Type:** All request and response bodies are `application/json`

---

## Table of Contents

1. [Global Conventions](#global-conventions)
2. [Authentication](#authentication)
3. [Health](#health)
4. [Users](#users)
5. [Players](#players) *(planned)*
6. [Games](#games) *(planned)*
7. [Sessions](#sessions) *(planned)*
8. [Stats](#stats) *(planned)*
9. [Quotes](#quotes) *(planned)*

---

## Global Conventions

### Base URL versioning

All endpoints are prefixed with `/api/v1`.

### Authentication header

Protected endpoints require a JWT bearer token in the `Authorization` header:

```
Authorization: Bearer <token>
```

The token is obtained from `POST /api/v1/auth/login` or `POST /api/v1/auth/register`.

### Timestamps

All timestamps are returned in **ISO 8601 UTC** format:

```
"2026-03-07T14:30:00Z"
```

### UUIDs

All `id` fields are **UUID v4** strings:

```
"a1b2c3d4-e5f6-7890-abcd-ef1234567890"
```

### Standard error response

Every error — regardless of endpoint — returns the same shape:

```json
{
  "error": {
    "status": 404,
    "message": "Player a1b2c3d4 not found"
  }
}
```

### HTTP status codes used

| Code | Meaning |
|---|---|
| `200` | Success |
| `201` | Resource created |
| `400` | Bad request (malformed input) |
| `401` | Unauthenticated (missing or invalid token) |
| `403` | Forbidden (authenticated but not authorized) |
| `404` | Resource not found |
| `409` | Conflict (e.g. duplicate email) |
| `422` | Validation error (field-level rule violations) |
| `500` | Internal server error |

---

## Authentication

### `POST /api/v1/auth/register`

Register a new admin user account.

**Authentication required:** No

#### Request body

```json
{
  "username": "franze",
  "email": "franze@example.com",
  "password": "supersecret123"
}
```

| Field | Type | Required | Rules |
|---|---|---|---|
| `username` | string | Yes | 3–50 characters |
| `email` | string | Yes | Valid email format |
| `password` | string | Yes | Minimum 8 characters |

#### Success response — `200 OK`

```json
{
  "token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "user": {
    "id": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
    "username": "franze",
    "email": "franze@example.com",
    "created_at": "2026-03-07T14:30:00Z",
    "updated_at": "2026-03-07T14:30:00Z"
  }
}
```

#### Error responses

| Status | Condition |
|---|---|
| `409 Conflict` | An account with that email already exists |
| `422 Unprocessable Entity` | Field validation failed (short username, invalid email, etc.) |

---

### `POST /api/v1/auth/login`

Log in with email and password. Returns a JWT token.

**Authentication required:** No

#### Request body

```json
{
  "email": "franze@example.com",
  "password": "supersecret123"
}
```

| Field | Type | Required |
|---|---|---|
| `email` | string | Yes |
| `password` | string | Yes |

#### Success response — `200 OK`

```json
{
  "token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "user": {
    "id": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
    "username": "franze",
    "email": "franze@example.com",
    "created_at": "2026-03-07T14:30:00Z",
    "updated_at": "2026-03-07T14:30:00Z"
  }
}
```

#### Error responses

| Status | Condition |
|---|---|
| `401 Unauthorized` | Email not found or password is incorrect |

> **Note:** Both "wrong email" and "wrong password" return the same `401` with message `"Invalid credentials"` intentionally — this prevents user enumeration.

---

## Health

### `GET /api/v1/health`

Liveness probe. Used by Docker and monitoring tools to confirm the service is running.

**Authentication required:** No

#### Success response — `200 OK`

```json
{
  "status": "ok",
  "service": "sna-game-cup-backend"
}
```

---

## Users

### `GET /api/v1/users/me`

Returns the profile of the currently authenticated user.

**Authentication required:** Yes

#### Success response — `200 OK`

```json
{
  "id": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
  "username": "franze",
  "email": "franze@example.com",
  "created_at": "2026-03-07T14:30:00Z",
  "updated_at": "2026-03-07T14:30:00Z"
}
```

#### Error responses

| Status | Condition |
|---|---|
| `401 Unauthorized` | Token missing, invalid, or expired |
| `404 Not Found` | User no longer exists in the database |

---

### `GET /api/v1/users/{id}`

Returns the profile of any user by UUID.

**Authentication required:** Yes

#### Path parameters

| Parameter | Type | Description |
|---|---|---|
| `id` | UUID | The user's unique identifier |

#### Success response — `200 OK`

```json
{
  "id": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
  "username": "franze",
  "email": "franze@example.com",
  "created_at": "2026-03-07T14:30:00Z",
  "updated_at": "2026-03-07T14:30:00Z"
}
```

#### Error responses

| Status | Condition |
|---|---|
| `401 Unauthorized` | Token missing, invalid, or expired |
| `404 Not Found` | No user found with the given ID |

---

## Players

> **Status: Planned** — routes not yet implemented.

Players are the competing individuals being tracked on the scoreboard. Distinct from admin `users` — a player does not need a login account.

---

### `POST /api/v1/players`

Create a new player.

**Authentication required:** Yes (admin only)

#### Request body

```json
{
  "display_name": "Franze",
  "avatar_url": "https://example.com/avatar.png"
}
```

| Field | Type | Required | Rules |
|---|---|---|---|
| `display_name` | string | Yes | 1–50 characters |
| `avatar_url` | string | No | Valid URL |

#### Success response — `201 Created`

```json
{
  "id": "b2c3d4e5-f6a7-8901-bcde-f12345678901",
  "display_name": "Franze",
  "avatar_url": "https://example.com/avatar.png",
  "created_at": "2026-03-07T14:30:00Z",
  "updated_at": "2026-03-07T14:30:00Z"
}
```

---

### `GET /api/v1/players`

List all players.

**Authentication required:** No (public endpoint)

#### Success response — `200 OK`

```json
[
  {
    "id": "b2c3d4e5-f6a7-8901-bcde-f12345678901",
    "display_name": "Franze",
    "avatar_url": "https://example.com/avatar.png",
    "created_at": "2026-03-07T14:30:00Z",
    "updated_at": "2026-03-07T14:30:00Z"
  },
  {
    "id": "c3d4e5f6-a7b8-9012-cdef-123456789012",
    "display_name": "Mikaela",
    "avatar_url": null,
    "created_at": "2026-03-07T14:30:00Z",
    "updated_at": "2026-03-07T14:30:00Z"
  }
]
```

---

### `GET /api/v1/players/{id}`

Get a single player by UUID.

**Authentication required:** No (public endpoint)

#### Path parameters

| Parameter | Type | Description |
|---|---|---|
| `id` | UUID | The player's unique identifier |

#### Success response — `200 OK`

```json
{
  "id": "b2c3d4e5-f6a7-8901-bcde-f12345678901",
  "display_name": "Franze",
  "avatar_url": "https://example.com/avatar.png",
  "created_at": "2026-03-07T14:30:00Z",
  "updated_at": "2026-03-07T14:30:00Z"
}
```

---

### `PATCH /api/v1/players/{id}`

Update a player's display name or avatar.

**Authentication required:** Yes (admin only)

#### Request body

All fields are optional — only include what you want to change.

```json
{
  "display_name": "Franze V2",
  "avatar_url": "https://example.com/new-avatar.png"
}
```

#### Success response — `200 OK`

Returns the updated player object (same shape as `GET /players/{id}`).

---

### `DELETE /api/v1/players/{id}`

Delete a player. Will fail if the player has associated session records.

**Authentication required:** Yes (admin only)

#### Success response — `200 OK`

```json
{
  "message": "Player deleted successfully"
}
```

#### Error responses

| Status | Condition |
|---|---|
| `404 Not Found` | Player not found |
| `409 Conflict` | Player has game sessions and cannot be deleted |

---

## Games

> **Status: Planned** — routes not yet implemented.

Games are the catalog of titles you play (e.g., Mario Kart, Street Fighter).

---

### `POST /api/v1/games`

Add a game to the catalog.

**Authentication required:** Yes (admin only)

#### Request body

```json
{
  "title": "Mario Kart 8",
  "category": "Racing"
}
```

| Field | Type | Required | Rules |
|---|---|---|---|
| `title` | string | Yes | 1–100 characters |
| `category` | string | No | e.g. Racing, Fighting, Puzzle, Sports |

#### Success response — `201 Created`

```json
{
  "id": "d4e5f6a7-b8c9-0123-defa-234567890123",
  "title": "Mario Kart 8",
  "category": "Racing",
  "created_at": "2026-03-07T14:30:00Z"
}
```

---

### `GET /api/v1/games`

List all games in the catalog.

**Authentication required:** No (public endpoint)

#### Query parameters

| Parameter | Type | Required | Description |
|---|---|---|---|
| `category` | string | No | Filter by category |

#### Success response — `200 OK`

```json
[
  {
    "id": "d4e5f6a7-b8c9-0123-defa-234567890123",
    "title": "Mario Kart 8",
    "category": "Racing",
    "created_at": "2026-03-07T14:30:00Z"
  }
]
```

---

### `DELETE /api/v1/games/{id}`

Remove a game from the catalog.

**Authentication required:** Yes (admin only)

#### Success response — `200 OK`

```json
{
  "message": "Game deleted successfully"
}
```

---

## Sessions

> **Status: Planned** — routes not yet implemented.

A session is a single logged game result: who played, which game, who won, how many points, and when.

---

### `POST /api/v1/sessions`

Log a new game result.

**Authentication required:** Yes (admin only)

#### Request body

```json
{
  "game_id": "d4e5f6a7-b8c9-0123-defa-234567890123",
  "winner_id": "b2c3d4e5-f6a7-8901-bcde-f12345678901",
  "loser_id": "c3d4e5f6-a7b8-9012-cdef-123456789012",
  "winner_points": 10,
  "loser_points": 5,
  "played_at": "2026-03-07T20:00:00Z",
  "notes": "Close match!"
}
```

| Field | Type | Required | Rules |
|---|---|---|---|
| `game_id` | UUID | Yes | Must exist in games catalog |
| `winner_id` | UUID | Yes | Must be an existing player |
| `loser_id` | UUID | Yes | Must be an existing player, different from `winner_id` |
| `winner_points` | integer | Yes | ≥ 0 |
| `loser_points` | integer | Yes | ≥ 0 |
| `played_at` | ISO 8601 datetime | Yes | Cannot be in the future |
| `notes` | string | No | Max 500 characters |

#### Success response — `201 Created`

```json
{
  "id": "e5f6a7b8-c9d0-1234-efab-345678901234",
  "game": {
    "id": "d4e5f6a7-b8c9-0123-defa-234567890123",
    "title": "Mario Kart 8",
    "category": "Racing"
  },
  "winner": {
    "id": "b2c3d4e5-f6a7-8901-bcde-f12345678901",
    "display_name": "Franze"
  },
  "loser": {
    "id": "c3d4e5f6-a7b8-9012-cdef-123456789012",
    "display_name": "Mikaela"
  },
  "winner_points": 10,
  "loser_points": 5,
  "played_at": "2026-03-07T20:00:00Z",
  "notes": "Close match!",
  "created_at": "2026-03-07T20:05:00Z"
}
```

---

### `GET /api/v1/sessions`

List game sessions. Used by the public Recent Activity Log.

**Authentication required:** No (public endpoint)

#### Query parameters

| Parameter | Type | Required | Description |
|---|---|---|---|
| `limit` | integer | No | Number of results (default: `20`, max: `100`) |
| `offset` | integer | No | Pagination offset (default: `0`) |
| `player_id` | UUID | No | Filter sessions involving a specific player |
| `game_id` | UUID | No | Filter sessions for a specific game |
| `from` | ISO 8601 date | No | Sessions on or after this date (e.g. `2026-03-01`) |
| `to` | ISO 8601 date | No | Sessions on or before this date (e.g. `2026-03-31`) |

#### Success response — `200 OK`

```json
{
  "data": [
    {
      "id": "e5f6a7b8-c9d0-1234-efab-345678901234",
      "game": {
        "id": "d4e5f6a7-b8c9-0123-defa-234567890123",
        "title": "Mario Kart 8",
        "category": "Racing"
      },
      "winner": {
        "id": "b2c3d4e5-f6a7-8901-bcde-f12345678901",
        "display_name": "Franze"
      },
      "loser": {
        "id": "c3d4e5f6-a7b8-9012-cdef-123456789012",
        "display_name": "Mikaela"
      },
      "winner_points": 10,
      "loser_points": 5,
      "played_at": "2026-03-07T20:00:00Z",
      "notes": "Close match!"
    }
  ],
  "total": 42,
  "limit": 20,
  "offset": 0
}
```

---

### `GET /api/v1/sessions/{id}`

Get a single session by UUID.

**Authentication required:** No (public endpoint)

#### Success response — `200 OK`

Returns the same session object shape as the individual items in `GET /sessions`.

---

### `PATCH /api/v1/sessions/{id}`

Edit a logged session (fix a typo, correct the score, etc.).

**Authentication required:** Yes (admin only)

#### Request body

All fields optional — include only what you want to change.

```json
{
  "winner_points": 12,
  "loser_points": 3,
  "notes": "Updated after recount"
}
```

#### Success response — `200 OK`

Returns the updated session object.

---

### `DELETE /api/v1/sessions/{id}`

Delete a session from the history.

**Authentication required:** Yes (admin only)

#### Success response — `200 OK`

```json
{
  "message": "Session deleted successfully"
}
```

---

## Stats

> **Status: Planned** — routes not yet implemented.

All stats endpoints are public and read-only. They are derived from session data.

---

### `GET /api/v1/stats/monthly`

Returns the current month's scoreboard — used by the **Current Month Dashboard**.

**Authentication required:** No

#### Query parameters

| Parameter | Type | Required | Description |
|---|---|---|---|
| `year` | integer | No | Defaults to current year |
| `month` | integer | No | `1`–`12`. Defaults to current month |

#### Success response — `200 OK`

```json
{
  "year": 2026,
  "month": 3,
  "month_name": "March",
  "standings": [
    {
      "player": {
        "id": "b2c3d4e5-f6a7-8901-bcde-f12345678901",
        "display_name": "Franze"
      },
      "wins": 8,
      "losses": 3,
      "total_points": 82,
      "win_rate": 0.73
    },
    {
      "player": {
        "id": "c3d4e5f6-a7b8-9012-cdef-123456789012",
        "display_name": "Mikaela"
      },
      "wins": 3,
      "losses": 8,
      "total_points": 41,
      "win_rate": 0.27
    }
  ],
  "total_sessions": 11,
  "leader": {
    "id": "b2c3d4e5-f6a7-8901-bcde-f12345678901",
    "display_name": "Franze"
  }
}
```

---

### `GET /api/v1/stats/yearly`

Returns the yearly champion board — used by the **Yearly Champion Board** section.

**Authentication required:** No

#### Query parameters

| Parameter | Type | Required | Description |
|---|---|---|---|
| `year` | integer | No | Defaults to current year |

#### Success response — `200 OK`

```json
{
  "year": 2026,
  "monthly_crowns": [
    {
      "month": 1,
      "month_name": "January",
      "winner": {
        "id": "c3d4e5f6-a7b8-9012-cdef-123456789012",
        "display_name": "Mikaela"
      },
      "wins": 10,
      "total_sessions": 17
    },
    {
      "month": 2,
      "month_name": "February",
      "winner": {
        "id": "b2c3d4e5-f6a7-8901-bcde-f12345678901",
        "display_name": "Franze"
      },
      "wins": 12,
      "total_sessions": 20
    },
    {
      "month": 3,
      "month_name": "March",
      "winner": null,
      "note": "Month in progress"
    }
  ],
  "yearly_standings": [
    {
      "player": {
        "id": "b2c3d4e5-f6a7-8901-bcde-f12345678901",
        "display_name": "Franze"
      },
      "monthly_crowns_won": 1,
      "total_wins": 20,
      "total_sessions": 37
    },
    {
      "player": {
        "id": "c3d4e5f6-a7b8-9012-cdef-123456789012",
        "display_name": "Mikaela"
      },
      "monthly_crowns_won": 1,
      "total_wins": 17,
      "total_sessions": 37
    }
  ],
  "current_yearly_leader": {
    "id": "b2c3d4e5-f6a7-8901-bcde-f12345678901",
    "display_name": "Franze"
  }
}
```

---

### `GET /api/v1/stats/games`

Returns per-game breakdowns — used by the **Game-Specific Stats** feature.

**Authentication required:** No

#### Query parameters

| Parameter | Type | Required | Description |
|---|---|---|---|
| `player_id` | UUID | No | Filter breakdown to a specific player |

#### Success response — `200 OK`

```json
[
  {
    "game": {
      "id": "d4e5f6a7-b8c9-0123-defa-234567890123",
      "title": "Mario Kart 8",
      "category": "Racing"
    },
    "total_sessions": 15,
    "player_stats": [
      {
        "player": {
          "id": "b2c3d4e5-f6a7-8901-bcde-f12345678901",
          "display_name": "Franze"
        },
        "wins": 9,
        "losses": 6,
        "win_rate": 0.60
      },
      {
        "player": {
          "id": "c3d4e5f6-a7b8-9012-cdef-123456789012",
          "display_name": "Mikaela"
        },
        "wins": 6,
        "losses": 9,
        "win_rate": 0.40
      }
    ]
  }
]
```

---

### `GET /api/v1/stats/activity`

Returns the recent activity log — used by the **Recent Activity Log** on the public scoreboard.

**Authentication required:** No

#### Query parameters

| Parameter | Type | Required | Description |
|---|---|---|---|
| `limit` | integer | No | Number of entries (default: `10`, max: `50`) |

#### Success response — `200 OK`

```json
[
  {
    "session_id": "e5f6a7b8-c9d0-1234-efab-345678901234",
    "game_title": "Mario Kart 8",
    "winner_name": "Franze",
    "winner_points": 10,
    "played_at": "2026-03-07T20:00:00Z",
    "relative_time": "2 hours ago"
  }
]
```

---

## Quotes

> **Status: Planned (optional fun feature)** — routes not yet implemented.

The monthly leader can set a custom trash-talk quote displayed on the public scoreboard dashboard.

---

### `GET /api/v1/quotes/active`

Returns the current active quote set by the current monthly leader.

**Authentication required:** No

#### Success response — `200 OK`

```json
{
  "id": "f6a7b8c9-d0e1-2345-fabc-456789012345",
  "text": "I am inevitable.",
  "player": {
    "id": "b2c3d4e5-f6a7-8901-bcde-f12345678901",
    "display_name": "Franze"
  },
  "set_at": "2026-03-07T18:00:00Z"
}
```

If no quote is set:

```json
null
```

---

### `PUT /api/v1/quotes/active`

Set or replace the active trash-talk quote. Only the current monthly leader is allowed to set it (enforced server-side).

**Authentication required:** Yes (admin only)

#### Request body

```json
{
  "player_id": "b2c3d4e5-f6a7-8901-bcde-f12345678901",
  "text": "I am inevitable."
}
```

| Field | Type | Required | Rules |
|---|---|---|---|
| `player_id` | UUID | Yes | Must be the current monthly leader |
| `text` | string | Yes | 1–280 characters |

#### Success response — `200 OK`

Returns the new quote object (same shape as `GET /quotes/active`).

#### Error responses

| Status | Condition |
|---|---|
| `403 Forbidden` | The given player is not the current monthly leader |
| `404 Not Found` | Player not found |

---

### `DELETE /api/v1/quotes/active`

Clear the active quote.

**Authentication required:** Yes (admin only)

#### Success response — `200 OK`

```json
{
  "message": "Quote cleared"
}
```

---

## Changelog

| Date | Change |
|---|---|
| 2026-03-07 | Initial document — auth, users, health implemented; players, games, sessions, stats, quotes contracted |
