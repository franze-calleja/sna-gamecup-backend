-- Sessions are individual logged game results.
-- Each session records who played, which game, who won and lost, the points, and when.
--
-- winner_id and loser_id both reference players and must be different.
-- Points are non-negative integers. The winner always has winner_points,
-- the loser always has loser_points (both are recorded so partial-point
-- or score-based games are supported, not just win/loss).
--
-- played_at is the real-world time of the match (can be backdated).
-- created_at is when the admin logged it into the system.

CREATE TABLE IF NOT EXISTS sessions (
    id            UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    game_id       UUID        NOT NULL REFERENCES games(id),
    winner_id     UUID        NOT NULL REFERENCES players(id),
    loser_id      UUID        NOT NULL REFERENCES players(id),
    winner_points INTEGER     NOT NULL DEFAULT 0 CHECK (winner_points >= 0),
    loser_points  INTEGER     NOT NULL DEFAULT 0 CHECK (loser_points >= 0),
    played_at     TIMESTAMPTZ NOT NULL,
    notes         TEXT,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    CONSTRAINT sessions_players_differ CHECK (winner_id <> loser_id)
);

-- Speed up scoreboard queries that filter by time ranges
CREATE INDEX idx_sessions_played_at ON sessions (played_at DESC);

-- Speed up per-player queries (wins, losses)
CREATE INDEX idx_sessions_winner_id ON sessions (winner_id);
CREATE INDEX idx_sessions_loser_id  ON sessions (loser_id);

-- Speed up per-game queries
CREATE INDEX idx_sessions_game_id ON sessions (game_id);

CREATE TRIGGER set_sessions_updated_at
    BEFORE UPDATE ON sessions
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();
