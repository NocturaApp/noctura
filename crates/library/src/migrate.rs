//! Migrările bibliotecii, fără framework (PLAN.md, secțiunea 8): fișiere SQL
//! numerotate în `migrations/`, iar `PRAGMA user_version` ține minte câte s-au
//! aplicat. O schimbare de tabele înseamnă un fișier nou la finalul listei,
//! niciodată o modificare a unuia vechi, care poate rula deja la cineva.

use rusqlite::Connection;

/// Migrarea `n` (numărând de la 1) e `MIGRATIONS[n - 1]`.
const MIGRATIONS: [&str; 3] = [
    include_str!("../migrations/001.sql"),
    include_str!("../migrations/002.sql"),
    include_str!("../migrations/003.sql"),
];

pub fn migrate(conn: &Connection) -> anyhow::Result<()> {
    let done: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    for (index, sql) in MIGRATIONS.iter().enumerate() {
        let number = index as i64 + 1;
        if number <= done {
            continue;
        }
        // Tabelele și numărul versiunii se schimbă împreună sau deloc, ca o
        // migrare întreruptă să nu lase biblioteca pe jumătate.
        let tx = conn.unchecked_transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", number)?;
        tx.commit()?;
    }
    Ok(())
}

/// Câte migrări are codul; testele verifică că biblioteca a ajuns la ultima.
#[cfg(test)]
pub fn latest() -> i64 {
    MIGRATIONS.len() as i64
}
