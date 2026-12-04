//! Unde ai rămas, pentru sincronizarea între dispozitive (PLAN.md, secțiunea 14):
//! fișierul cu titlul lui, poziția și ora schimbării în milisecunde de la 1970.
//! Ora vine din `updated_at`, ca o poziție venită de pe alt dispozitiv să se poată
//! compara cu a noastră: pentru fiecare fișier câștigă cea mai nouă.

use rusqlite::{OptionalExtension, Row, params};

use crate::Library;
use crate::known::{Known, known_of};

/// O poziție de trimis sau primită de pe alt dispozitiv.
pub struct Synced {
    pub known: Known,
    pub position_s: f64,
    /// 0 dacă durata încă nu e cunoscută.
    pub duration_s: f64,
    pub finished: bool,
    pub changed_ms: i64,
}

/// `updated_at` (text ISO, cu milisecunde) ca milisecunde de la 1970.
const CHANGED_MS: &str = "CAST(ROUND((julianday(p.updated_at) - 2440587.5) * 86400000) AS INTEGER)";

impl Library {
    /// Toate pozițiile: la legarea unui profil, dispozitivul își trimite tot istoricul.
    pub fn all_synced(&self) -> anyhow::Result<Vec<Synced>> {
        let sql = format!("SELECT {}", synced_columns());
        let mut query = self.conn.prepare(&sql)?;
        let mut list = Vec::new();
        for row in query.query_map(params![], synced_of)? {
            list.push(row?);
        }
        Ok(list)
    }

    /// Poziția unui fișier, după ce s-a salvat; `None` dacă n-a fost pornit.
    pub fn synced_file(&self, file_id: i64) -> anyhow::Result<Option<Synced>> {
        let sql = format!("SELECT {} AND m.id = ?1", synced_columns());
        let found = self
            .conn
            .query_row(&sql, params![file_id], synced_of)
            .optional()?;
        Ok(found)
    }

    /// O poziție de pe alt dispozitiv. Se scrie doar dacă e mai nouă decât a
    /// noastră, cu ora ei, nu cu cea de acum; întoarce dacă s-a scris.
    pub fn apply_synced(&self, synced: &Synced) -> anyhow::Result<bool> {
        let file_id = self.watch(&synced.known.title, &synced.known.file)?;
        let ours: Option<i64> = self
            .conn
            .query_row(
                &format!("SELECT {CHANGED_MS} FROM watch_progress p WHERE p.media_file_id = ?1"),
                params![file_id],
                |row| row.get(0),
            )
            .optional()?;
        if ours.is_some_and(|ours| ours >= synced.changed_ms) {
            return Ok(false);
        }
        let tx = self.conn.unchecked_transaction()?;
        if synced.duration_s > 0. {
            tx.execute(
                "UPDATE media_files SET duration_s = ?2 WHERE id = ?1",
                params![file_id, synced.duration_s],
            )?;
        }
        tx.execute(
            "INSERT INTO watch_progress (media_file_id, position_s, finished, updated_at)
             VALUES (?1, ?2, ?3, strftime('%Y-%m-%dT%H:%M:%fZ', ?4 / 1000.0, 'unixepoch'))
             ON CONFLICT (media_file_id) DO UPDATE SET position_s = excluded.position_s,
               finished = excluded.finished, updated_at = excluded.updated_at",
            params![
                file_id,
                synced.position_s,
                synced.finished,
                synced.changed_ms
            ],
        )?;
        tx.commit()?;
        Ok(true)
    }
}

/// Coloanele lui `Known`, în ordinea din `known_of`, apoi poziția; doar fișierele
/// pornite măcar o dată. `WHERE 1 = 1` lasă loc unui `AND` în plus.
fn synced_columns() -> String {
    format!(
        "t.kind, t.title, COALESCE(t.poster_file, ''), t.source, COALESCE(t.source_id, ''),
         m.infohash, m.file_index, m.file_name, m.magnet, m.season, m.episode,
         p.position_s, COALESCE(m.duration_s, 0), p.finished, {CHANGED_MS}
         FROM media_files m JOIN titles t ON t.id = m.title_id
         JOIN watch_progress p ON p.media_file_id = m.id WHERE 1 = 1"
    )
}

fn synced_of(row: &Row) -> rusqlite::Result<Synced> {
    Ok(Synced {
        known: known_of(row)?,
        position_s: row.get(11)?,
        duration_s: row.get(12)?,
        finished: row.get::<_, i64>(13)? != 0,
        changed_ms: row.get(14)?,
    })
}
