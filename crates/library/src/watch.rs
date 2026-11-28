//! „Se vede filmul acesta”: titlul și fișierul lui ajung în bibliotecă la prima
//! redare, iar după aceea se găsesc din nou, după sursă și după infohash.

use rusqlite::{OptionalExtension, params};

use crate::Library;

/// Ce este filmul. `source` și `source_id` îl identifică (de exemplu `tmdb` și
/// id-ul de acolo), ca același film din două torente să fie un singur titlu.
pub struct Title {
    /// movie / series / episode / collection / photos / other
    pub kind: String,
    pub name: String,
    /// Imaginea titlului, salvată separat de cache.
    pub poster: String,
    pub source: String,
    pub source_id: String,
}

/// Fișierul concret din torrent: infohash-ul și indexul îl identifică stabil.
#[derive(Clone, Debug, PartialEq)]
pub struct MediaFile {
    pub infohash: String,
    pub file_index: i64,
    pub file_name: String,
    /// Linkul magnet sau .torrent, ca filmul să poată porni din nou după ștergere.
    pub magnet: String,
    /// Episodul din fișier, la seriale; `season` lipsește la capitole („Cap. 4”).
    pub season: Option<i64>,
    pub episode: Option<i64>,
}

impl Library {
    /// Ține minte că se vede fișierul; dă id-ul lui, pentru `save_position`.
    pub fn watch(&self, title: &Title, file: &MediaFile) -> anyhow::Result<i64> {
        let title_id = self.title_id(title)?;
        // Fișierul rămâne la primul lui titlu; linkul se reînnoiește, poate s-a mutat.
        // Episodul se scrie doar când e știut, ca o redare ca film să nu-l șteargă.
        self.conn.execute(
            "INSERT INTO media_files (title_id, infohash, file_index, file_name, magnet,
                                      season, episode)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT (infohash, file_index) DO UPDATE SET magnet = excluded.magnet,
               season = CASE WHEN excluded.episode IS NULL THEN media_files.season
                             ELSE excluded.season END,
               episode = COALESCE(excluded.episode, media_files.episode)",
            params![
                title_id,
                file.infohash,
                file.file_index,
                file.file_name,
                file.magnet,
                file.season,
                file.episode
            ],
        )?;
        let id = self.conn.query_row(
            "SELECT id FROM media_files WHERE infohash = ?1 AND file_index = ?2",
            params![file.infohash, file.file_index],
            |row| row.get(0),
        )?;
        Ok(id)
    }

    /// Id-ul titlului, adăugat acum dacă biblioteca nu-l are încă.
    pub(crate) fn title_id(&self, title: &Title) -> anyhow::Result<i64> {
        let found = self
            .conn
            .query_row(
                "SELECT id FROM titles WHERE source = ?1 AND source_id = ?2",
                params![title.source, title.source_id],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(id) = found {
            return Ok(id);
        }
        self.conn.execute(
            "INSERT INTO titles (kind, title, poster_file, source, source_id)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                title.kind,
                title.name,
                title.poster,
                title.source,
                title.source_id
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }
}
