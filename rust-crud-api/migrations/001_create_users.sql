-- Creates the users table on first migration.
-- BIGSERIAL generates a 64-bit, increasing primary key for each row.
CREATE TABLE IF NOT EXISTS users (
    id BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL,
    email TEXT NOT NULL UNIQUE
);
