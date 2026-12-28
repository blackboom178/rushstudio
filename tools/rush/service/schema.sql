CREATE TABLE reports (id INTEGER PRIMARY KEY, sent_at TEXT NOT NULL, text TEXT NOT NULL);
CREATE INDEX reports_sent_at ON reports (sent_at);
CREATE TABLE release (build INTEGER PRIMARY KEY, version TEXT NOT NULL, notes TEXT, page TEXT);
CREATE TABLE recent (box INTEGER NOT NULL, at INTEGER NOT NULL);
-- Since build 22:
ALTER TABLE release ADD COLUMN link TEXT;
ALTER TABLE release ADD COLUMN bytes INTEGER;
ALTER TABLE release ADD COLUMN sha256 TEXT;
CREATE INDEX recent_box ON recent (box);
CREATE TABLE days (day TEXT PRIMARY KEY, people INTEGER NOT NULL, fresh INTEGER NOT NULL);
CREATE TABLE once (n TEXT PRIMARY KEY, day TEXT NOT NULL) WITHOUT ROWID;
CREATE INDEX once_day ON once (day);
CREATE TABLE doors (mark TEXT PRIMARY KEY, kind TEXT NOT NULL, until INTEGER NOT NULL) WITHOUT ROWID;
-- Since build 25: the app file itself, in parts, lies in the KV store FILES.
ALTER TABLE release ADD COLUMN part INTEGER; -- bytes in each part; empty when `link` leads elsewhere
ALTER TABLE release ADD COLUMN oldest INTEGER; -- builds before this one have to update
CREATE TABLE drafts (sha256 TEXT PRIMARY KEY, build INTEGER NOT NULL, version TEXT NOT NULL, bytes INTEGER NOT NULL, part INTEGER NOT NULL, whole INTEGER NOT NULL DEFAULT 0, at INTEGER NOT NULL) WITHOUT ROWID;
-- Since build 26: news on Home. A picture lies in FILES as news/<id>.
CREATE TABLE news (id INTEGER PRIMARY KEY AUTOINCREMENT, title TEXT NOT NULL, text TEXT NOT NULL, link TEXT NOT NULL, picture INTEGER NOT NULL DEFAULT 0, at INTEGER NOT NULL);
-- Since build 28: games shared by link. The game lies in FILES as game/<code>.
CREATE TABLE games (code TEXT PRIMARY KEY, name TEXT NOT NULL, bytes INTEGER NOT NULL, mark TEXT NOT NULL, at INTEGER NOT NULL, until INTEGER NOT NULL, opens INTEGER NOT NULL DEFAULT 0, hidden INTEGER NOT NULL DEFAULT 0) WITHOUT ROWID;
CREATE INDEX games_until ON games (until);
CREATE TABLE game_reports (code TEXT NOT NULL, who TEXT NOT NULL, PRIMARY KEY (code, who)) WITHOUT ROWID;
