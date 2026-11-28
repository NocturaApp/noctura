//! Rândul „Continuă vizionarea”: titlurile începute și nevăzute până la capăt,
//! cele atinse cel mai de curând primele.

use rusqlite::params;

use crate::Library;
use crate::progress::Progress;

/// Un titlu de continuat, cu tot ce trebuie pentru card și pentru „Redă”.
pub struct Resume {
    pub name: String,
    pub poster: String,
    pub source: String,
    pub source_id: String,
    pub progress: Progress,
}

impl Library {
    /// Cel mult `limit` titluri; un titlu văzut din două torente apare o singură
    /// dată, cu fișierul atins ultimul.
    pub fn continue_watching(&self, limit: usize) -> anyhow::Result<Vec<Resume>> {
        let mut query = self.conn.prepare(
            "SELECT t.title, COALESCE(t.poster_file, ''), t.source, COALESCE(t.source_id, ''),
                    p.position_s, m.duration_s, p.finished
             FROM watch_progress p
             JOIN media_files m ON m.id = p.media_file_id
             JOIN titles t ON t.id = m.title_id
             WHERE p.finished = 0
             ORDER BY p.updated_at DESC, p.media_file_id DESC",
        )?;
        let rows = query.query_map(params![], |row| {
            Ok(Resume {
                name: row.get(0)?,
                poster: row.get(1)?,
                source: row.get(2)?,
                source_id: row.get(3)?,
                progress: Progress::from_row(row, 4)?,
            })
        })?;
        let mut list: Vec<Resume> = Vec::new();
        for row in rows {
            let resume = row?;
            let seen = list
                .iter()
                .any(|r| r.source == resume.source && r.source_id == resume.source_id);
            if !seen && list.len() < limit {
                list.push(resume);
            }
        }
        Ok(list)
    }
}
