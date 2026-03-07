-- Quotes is the optional trash-talk board.
-- Only one quote can be active at a time (enforced by the partial unique index below).
-- The active quote belongs to the current monthly leader and is set by an admin.
-- When leadership changes, the old quote is deactivated (is_active = FALSE)
-- and the new leader sets a fresh one.

CREATE TABLE IF NOT EXISTS quotes (
    id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    player_id  UUID        NOT NULL REFERENCES players(id),
    text       VARCHAR(280) NOT NULL,
    is_active  BOOLEAN     NOT NULL DEFAULT TRUE,
    set_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Enforce that only one quote can be active at a time.
-- The WHERE clause makes this a partial index — it only affects rows where is_active = TRUE.
CREATE UNIQUE INDEX idx_quotes_single_active ON quotes (is_active) WHERE (is_active = TRUE);
