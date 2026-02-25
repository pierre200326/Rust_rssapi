CREATE TABLE IF NOT EXISTS users (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    username    TEXT NOT NULL UNIQUE,
    password    TEXT NOT NULL  -- argon2 hash
);

CREATE TABLE IF NOT EXISTS feeds (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    slug        TEXT NOT NULL UNIQUE,  -- utilisé dans l'URL
    title       TEXT NOT NULL,
    is_private  INTEGER NOT NULL DEFAULT 0,  -- 0 = public, 1 = private
    owner_id    INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS feed_items (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    feed_id     INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    title       TEXT NOT NULL,
    content     TEXT,
    pub_date    TEXT NOT NULL DEFAULT (datetime('now'))
);