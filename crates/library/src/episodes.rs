//! Progresul fiecărui episod al unui serial, pentru lista de episoade: „Văzut”,
//! „Rămas 8 min” sau nimic. Un episod văzut din două torente are progresul
//! fișierului atins ultimul.

use rusqlite::params;

use crate::Library;
use crate::progress::Progress;

pub struct EpisodeSeen {
    /// Lipsește la capitolele fără sezoane („Cap. 4”).
    pub season: Option<i64>,
    pub episode: i64,
    pub progress: Progress,
}

impl Library {
    /// Episoadele începute ale titlului, cel atins ultimul primul.
    pub fn episodes_seen(&self, source: &str, source_id: &str) -> anyhow::Result<Vec<EpisodeSeen>> {
        let mut query = self.conn.prepare(
            "SELECT m.season, m.episode, p.position_s, m.duration_s, p.finished
             FROM watch_progress p
             JOIN media_files m ON m.id = p.media_file_id
             JOIN titles t ON t.id = m.title_id
             WHERE t.source = ?1 AND t.source_id = ?2 AND m.episode IS NOT NULL
             ORDER BY p.updated_at DESC, p.media_file_id DESC",
        )?;
        let rows = query.query_map(params![source, source_id], |row| {
            Ok(EpisodeSeen {
                season: row.get(0)?,
                episode: row.get(1)?,
                progress: Progress::from_row(row, 2)?,
            })
        })?;
        let mut list: Vec<EpisodeSeen> = Vec::new();
        for row in rows {
            let seen = row?;
            let known = list
                .iter()
                .any(|s| s.season == seen.season && s.episode == seen.episode);
            if !known {
                list.push(seen);
            }
        }
        Ok(list)
    }
}
