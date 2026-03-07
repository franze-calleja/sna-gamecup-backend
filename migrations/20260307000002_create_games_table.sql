-- Games is the catalog of titles that can be played.
-- e.g. Mario Kart 8, Street Fighter 6, Stardew Valley
-- Category is a free-text label for grouping (Racing, Fighting, Puzzle, etc.)

CREATE TABLE IF NOT EXISTS games (
    id         UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    title      VARCHAR(100) NOT NULL,
    category   VARCHAR(50),
    created_at TIMESTAMPTZ  NOT NULL DEFAULT NOW(),

    CONSTRAINT games_title_unique UNIQUE (title)
);
