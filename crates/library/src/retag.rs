//! Un titlu își poate schimba sursa: titlurile demo de la început („demo”, cu
//! numele ca id) sunt de fapt titluri Internet Archive, cu identificatorul lor.
//! Mutarea păstrează fișierele și progresul, ca „Continuă vizionarea” să nu piardă nimic.

use rusqlite::{OptionalExtension, params};

use crate::Library;
use crate::watch::Title;

impl Library {
    /// Trece fișierele titlului `old_source`/`old_id` la `title` (care se creează
    /// dacă nu există) și șterge titlul vechi. Fără titlul vechi nu face nimic, deci
    /// se poate chema la fiecare pornire.
    pub fn retag(&self, old_source: &str, old_id: &str, title: &Title) -> anyhow::Result<()> {
        let old: Option<i64> = self
            .conn
            .query_row(
                "SELECT id FROM titles WHERE source = ?1 AND source_id = ?2",
                params![old_source, old_id],
                |row| row.get(0),
            )
            .optional()?;
        let Some(old) = old else {
            return Ok(());
        };
        // Titlul nou, fișierele mutate și cel vechi șters, toate odată sau deloc.
        let tx = self.conn.unchecked_transaction()?;
        let new = self.title_id(title)?;
        // Aceeași sursă și același id: titlul e deja unde trebuie.
        if new == old {
            return Ok(());
        }
        tx.execute(
            "UPDATE media_files SET title_id = ?1 WHERE title_id = ?2",
            params![new, old],
        )?;
        tx.execute("DELETE FROM titles WHERE id = ?1", params![old])?;
        tx.commit()?;
        Ok(())
    }
}
