-- Prima versiune a bibliotecii: tabelele din PLAN.md, secțiunea 8.
-- `source_stats` există de acum, dar o folosește abia alegerea automată a sursei.

-- Ce este (film, episod, album foto); vine din metadate.
CREATE TABLE titles (
  id           INTEGER PRIMARY KEY,
  kind         TEXT NOT NULL,
  parent_id    INTEGER REFERENCES titles(id),
  part_no      INTEGER,
  title        TEXT NOT NULL,
  year         INTEGER,
  season       INTEGER,
  episode      INTEGER,
  overview     TEXT,
  poster_file  TEXT,
  source       TEXT NOT NULL,
  source_id    TEXT,
  user_fixed   INTEGER DEFAULT 0
);

-- Fișierul concret: identificat stabil prin infohash + indexul fișierului.
-- `magnet` e linkul magnet sau .torrent, ca filmul să pornească și după ștergerea din cache.
CREATE TABLE media_files (
  id          INTEGER PRIMARY KEY,
  title_id    INTEGER REFERENCES titles(id),
  infohash    TEXT NOT NULL,
  file_index  INTEGER NOT NULL,
  file_name   TEXT NOT NULL,
  magnet      TEXT NOT NULL,
  duration_s  REAL,
  UNIQUE (infohash, file_index)
);

-- Unde ai rămas (un rând per fișier).
CREATE TABLE watch_progress (
  media_file_id  INTEGER PRIMARY KEY REFERENCES media_files(id),
  position_s     REAL NOT NULL,
  finished       INTEGER DEFAULT 0,
  updated_at     TEXT NOT NULL
);

-- Fiecare sesiune de vizionare, pentru statistici și „văzut recent”.
CREATE TABLE watch_sessions (
  id             INTEGER PRIMARY KEY,
  media_file_id  INTEGER REFERENCES media_files(id),
  started_at     TEXT NOT NULL,
  ended_at       TEXT,
  watched_s      REAL DEFAULT 0
);

-- Viteza văzută de curând la fiecare sursă, pentru alegerea automată (secțiunea 4c).
CREATE TABLE source_stats (
  source       TEXT NOT NULL,
  infohash     TEXT NOT NULL,
  seen_at      TEXT NOT NULL,
  peers        INTEGER,
  bytes_per_s  REAL,
  PRIMARY KEY (source, infohash)
);

-- Titlul se caută după sursă și id la fiecare pornire a unui film.
CREATE INDEX titles_by_source ON titles (source, source_id);
