//! Limita pentru fișierele `.torrent` păstrate (`metainfo.rs`). Fiecare magnet
//! deschis lasă unul, chiar dacă filmul n-a pornit niciodată (a pierdut cursa,
//! omul a renunțat), iar `pieces::forget` le șterge doar cu filmul, cât torrentul
//! e în sesiune. Fără limită, folderul `.pieces` ar crește la nesfârșit.
//!
//! Păstrăm cele mai noi `KEEP`, după ultima folosire (`metainfo::keep` le
//! actualizează data). Unul șters nu strică nimic: lista se cere din nou de la peers.
//! Fișierele `.bitv` nu se ating aici: fără ele un film mare se verifică din nou tot.

use std::path::Path;
use std::time::SystemTime;

use crate::pieces;

/// Câte liste păstrăm. Una are de obicei 10–50 KB, deci cel mult câțiva MB.
pub const KEEP: usize = 200;

/// Șterge listele cele mai vechi peste `KEEP` și temporarele rămase de la o
/// scriere întreruptă. Rulează pe un fir de blocare, la curățenia cache-ului.
pub fn prune(cache: &Path) {
    let mut kept = Vec::new();
    let Ok(entries) = std::fs::read_dir(pieces::folder(cache)) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let used = entry.metadata().and_then(|meta| meta.modified());
        let used = used.unwrap_or(SystemTime::UNIX_EPOCH);
        match path.extension().and_then(|extension| extension.to_str()) {
            Some("torrent") => kept.push((used, path)),
            Some("tmp") if old(used) => remove(&path),
            _ => {}
        }
    }
    // Cele mai noi întâi; restul pleacă.
    kept.sort_by_key(|(used, _)| std::cmp::Reverse(*used));
    for (_, path) in kept.iter().skip(KEEP) {
        remove(path);
    }
}

/// Un temporar mai vechi de o oră nu mai e scris de nimeni.
fn old(written: SystemTime) -> bool {
    match written.elapsed() {
        Ok(age) => age.as_secs() > 3600,
        Err(_) => false,
    }
}

fn remove(path: &Path) {
    if let Err(error) = std::fs::remove_file(path) {
        eprintln!("noctura-torrent: nu pot șterge {}: {error}", path.display());
    }
}
