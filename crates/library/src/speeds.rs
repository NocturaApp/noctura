//! Viteza văzută de curând la fiecare sursă (PLAN.md, secțiunea 4c, tabela
//! `source_stats` din prima migrare): cursa dintre candidați o măsoară, iar
//! data viitoare scorul inițial dă un mic bonus surselor care au mers repede.
//! Rețeaua se schimbă des, deci păstrăm doar ultimele `KEEP_DAYS` zile.

use rusqlite::params;

use crate::Library;
use crate::progress::NOW;

/// Câte zile ține o măsurătoare; după aceea nu mai spune nimic despre azi.
pub const KEEP_DAYS: u32 = 7;

/// O măsurătoare: sursa (numele add-on-ului), torrentul și viteza lui.
#[derive(Clone, Debug, PartialEq)]
pub struct Speed {
    pub source: String,
    pub infohash: String,
    pub peers: i64,
    pub bytes_per_s: f64,
}

impl Library {
    /// Scrie măsurătoarea peste cea veche a aceleiași perechi și le uită pe cele prea vechi.
    pub fn save_speed(&self, speed: &Speed) -> anyhow::Result<()> {
        let sql = format!(
            "INSERT INTO source_stats (source, infohash, seen_at, peers, bytes_per_s)
             VALUES (?1, ?2, {NOW}, ?3, ?4)
             ON CONFLICT (source, infohash) DO UPDATE SET seen_at = excluded.seen_at,
               peers = excluded.peers, bytes_per_s = excluded.bytes_per_s"
        );
        let values = params![speed.source, speed.infohash, speed.peers, speed.bytes_per_s];
        self.conn.execute(&sql, values)?;
        self.conn.execute(
            "DELETE FROM source_stats WHERE seen_at < strftime('%Y-%m-%dT%H:%M:%fZ', 'now', ?1)",
            params![format!("-{KEEP_DAYS} days")],
        )?;
        Ok(())
    }

    /// Măsurătorile din ultimele `KEEP_DAYS` zile.
    pub fn recent_speeds(&self) -> anyhow::Result<Vec<Speed>> {
        let mut query = self.conn.prepare(
            "SELECT source, infohash, COALESCE(peers, 0), COALESCE(bytes_per_s, 0)
             FROM source_stats
             WHERE seen_at >= strftime('%Y-%m-%dT%H:%M:%fZ', 'now', ?1)",
        )?;
        let rows = query.query_map(params![format!("-{KEEP_DAYS} days")], |row| {
            Ok(Speed {
                source: row.get(0)?,
                infohash: row.get(1)?,
                peers: row.get(2)?,
                bytes_per_s: row.get(3)?,
            })
        })?;
        let mut list = Vec::new();
        for row in rows {
            list.push(row?);
        }
        Ok(list)
    }
}
