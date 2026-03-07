-- Players are the competing individuals tracked on the scoreboard.
-- They are completely separate from admin users (users table).
-- A player does not need a login — they are just tracked entities.

CREATE TABLE IF NOT EXISTS players (
    id           UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    display_name VARCHAR(50)  NOT NULL,
    avatar_url   TEXT,
    is_active    BOOLEAN      NOT NULL DEFAULT TRUE,
    created_at   TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at   TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

CREATE TRIGGER set_players_updated_at
    BEFORE UPDATE ON players
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();
