//! Tot ce știe biblioteca, pentru serverul de acasă (`noctura-server`): fiecare
//! fișier cu titlul lui și linkul din care pornește din nou. Pagina web îl arată
//! ca listă de filme, iar un fișier se găsește după infohash și index.

use rusqlite::{OptionalExtension, Row, params};

use crate::Library;
use crate::progress::Progress;
use crate::watch::{MediaFile, Title};

/// Un fișier din bibliotecă, cu titlul lui.
pub struct Known {
    pub title: Title,
    pub file: MediaFile,
}

/// Coloanele comune ale celor două interogări de mai jos.
const COLUMNS: &str = "t.kind, t.title, COALESCE(t.poster_file, ''), t.source,
    COALESCE(t.source_id, ''), m.infohash, m.file_index, m.file_name, m.magnet,
    m.season, m.episode
    FROM media_files m JOIN titles t ON t.id = m.title_id";

impl Library {
    /// Toate fișierele, pe titluri în ordine alfabetică, cu episoadele în ordine.
    pub fn known_files(&self) -> anyhow::Result<Vec<Known>> {
        let sql = format!(
            "SELECT {COLUMNS}
             ORDER BY t.title COLLATE NOCASE, t.id, m.season, m.episode, m.file_name"
        );
        let mut query = self.conn.prepare(&sql)?;
        let rows = query.query_map(params![], known_of)?;
        let mut list = Vec::new();
        for row in rows {
            list.push(row?);
        }
        Ok(list)
    }

    /// Fișierul cu infohash-ul și indexul dat; `None` dacă biblioteca nu-l știe.
    pub fn find_file(&self, infohash: &str, file_index: i64) -> anyhow::Result<Option<Known>> {
        let sql = format!("SELECT {COLUMNS} WHERE m.infohash = ?1 AND m.file_index = ?2");
        let found = self
            .conn
            .query_row(&sql, params![infohash, file_index], known_of)
            .optional()?;
        Ok(found)
    }

    /// Unde ai rămas în fișierul dat după infohash și index.
    pub fn progress_of(&self, infohash: &str, file_index: i64) -> anyhow::Result<Option<Progress>> {
        let found = self
            .conn
            .query_row(
                "SELECT p.position_s, m.duration_s, p.finished
                 FROM watch_progress p JOIN media_files m ON m.id = p.media_file_id
                 WHERE m.infohash = ?1 AND m.file_index = ?2",
                params![infohash, file_index],
                |row| Progress::from_row(row, 0),
            )
            .optional()?;
        Ok(found)
    }
}

pub(crate) fn known_of(row: &Row) -> rusqlite::Result<Known> {
    let title = Title {
        kind: row.get(0)?,
        name: row.get(1)?,
        poster: row.get(2)?,
        source: row.get(3)?,
        source_id: row.get(4)?,
    };
    let file = MediaFile {
        infohash: row.get(5)?,
        file_index: row.get(6)?,
        file_name: row.get(7)?,
        magnet: row.get(8)?,
        season: row.get(9)?,
        episode: row.get(10)?,
    };
    Ok(Known { title, file })
}
