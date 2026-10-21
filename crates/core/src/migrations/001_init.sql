CREATE TABLE notes (
    id INTEGER PRIMARY KEY,
    title TEXT NOT NULL,
    body TEXT NOT NULL DEFAULT '',
    updated_at TEXT NOT NULL
);

CREATE TABLE classes (
    id INTEGER PRIMARY KEY,
    title TEXT NOT NULL,
    weekday INTEGER NOT NULL CHECK (weekday BETWEEN 0 AND 6),
    start_time TEXT NOT NULL,
    end_time TEXT NOT NULL,
    room TEXT NOT NULL DEFAULT '',
    colour TEXT NOT NULL DEFAULT '#4f7cac'
);

CREATE TABLE one_offs (
    id INTEGER PRIMARY KEY,
    title TEXT NOT NULL,
    start_at TEXT NOT NULL,
    end_at TEXT NOT NULL,
    done INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE pomodoro_sessions (
    id INTEGER PRIMARY KEY,
    finished_at TEXT NOT NULL,
    seconds INTEGER NOT NULL,
    subject TEXT NOT NULL DEFAULT ''
);

CREATE TABLE categories (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    budget_cents INTEGER
);

CREATE TABLE entries (
    id INTEGER PRIMARY KEY,
    cents INTEGER NOT NULL,
    category_id INTEGER NOT NULL REFERENCES categories (id) ON DELETE CASCADE,
    note TEXT NOT NULL DEFAULT '',
    day TEXT NOT NULL
);

CREATE TABLE study_groups (
    calendar_id TEXT PRIMARY KEY,
    name TEXT NOT NULL
);

CREATE TABLE settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
