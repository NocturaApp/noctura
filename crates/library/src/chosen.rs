//! Varianta aleasă de om pentru un titlu (PLAN.md, secțiunea 4c): alegerea
//! manuală are prioritate față de cea automată și se ține minte, ca „Redă” să
//! pornească data viitoare exact ce a ales. Biblioteca ține doar cheia variantei;
//! ce înseamnă ea știe aplicația.

use rusqlite::{OptionalExtension, params};

use crate::Library;
use crate::progress::NOW;

impl Library {
    /// Ține minte `version` pentru titlu, în locul alegerii de data trecută.
    pub fn choose_version(
        &self,
        source: &str,
        source_id: &str,
        version: &str,
    ) -> anyhow::Result<()> {
        let sql = format!(
            "INSERT INTO chosen_versions (source, source_id, version, chosen_at)
             VALUES (?1, ?2, ?3, {NOW})
             ON CONFLICT (source, source_id) DO UPDATE SET version = excluded.version,
               chosen_at = excluded.chosen_at"
        );
        self.conn
            .execute(&sql, params![source, source_id, version])?;
        Ok(())
    }

    /// Varianta aleasă pentru titlu; `None` dacă omul n-a ales niciuna.
    pub fn chosen_version(&self, source: &str, source_id: &str) -> anyhow::Result<Option<String>> {
        let found = self
            .conn
            .query_row(
                "SELECT version FROM chosen_versions WHERE source = ?1 AND source_id = ?2",
                params![source, source_id],
                |row| row.get(0),
            )
            .optional()?;
        Ok(found)
    }

    /// Titlul se întoarce la alegerea automată.
    pub fn forget_version(&self, source: &str, source_id: &str) -> anyhow::Result<()> {
        self.conn.execute(
            "DELETE FROM chosen_versions WHERE source = ?1 AND source_id = ?2",
            params![source, source_id],
        )?;
        Ok(())
    }
}
