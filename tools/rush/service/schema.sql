CREATE TABLE reports (id INTEGER PRIMARY KEY, sent_at TEXT NOT NULL, text TEXT NOT NULL);
CREATE INDEX reports_sent_at ON reports (sent_at);
CREATE TABLE release (build INTEGER PRIMARY KEY, version TEXT NOT NULL, notes TEXT, page TEXT);
CREATE TABLE recent (box INTEGER NOT NULL, at INTEGER NOT NULL);
