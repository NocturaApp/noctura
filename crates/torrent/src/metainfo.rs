//! Metadatele torrentelor deschise din magnet, ținute minte între „Redă”-uri. Un
//! magnet are doar infohash-ul: lista de fișiere vine de la peers, iar librqbit o
//! cere din nou la fiecare deschidere, chiar dacă torrentul e deja în sesiune sau
//! filmul e tot pe disc. Cât durează asta se vede în jurnal, la „lista de fișiere”:
//! de obicei o secundă, la un roi slab mult mai mult. Așa că păstrăm fișierul
//! `.torrent` al fiecărui magnet în `.pieces`, lângă `<infohash>.bitv`, cu aceeași
//! soartă: `pieces::forget` le șterge pe amândouă odată cu filmul. Cele rămase fără
//! film (un magnet doar listat, un film șters după o repornire) le limitează
//! `metainfo_prune.rs`.
//!
//! Un link `.torrent` (Internet Archive) nu trece pe aici: infohash-ul lui se află
//! abia după descărcare, iar Arhiva poate schimba fișierul când se schimbă itemul.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use librqbit::{Magnet, Session};

use crate::cache_scan::touch;
use crate::pieces;

/// Infohash-ul unui magnet, scris ca în restul motorului (hex, litere mici).
pub fn magnet_hash(source: &str) -> Option<String> {
    if !source.starts_with("magnet:") {
        return None;
    }
    let magnet = Magnet::parse(source).ok()?;
    Some(magnet.as_id20()?.as_string())
}

/// Trackerele din magnet (`tr=`). Fișierul păstrat le are pe ale primului magnet;
/// alt add-on poate da același torrent cu alte trackere, și nu vrem să le pierdem.
pub fn magnet_trackers(source: &str) -> Vec<String> {
    if !source.starts_with("magnet:") {
        return Vec::new();
    }
    match Magnet::parse(source) {
        Ok(magnet) => magnet.trackers,
        Err(_) => Vec::new(),
    }
}

pub fn path(cache: &Path, info_hash: &str) -> PathBuf {
    pieces::folder(cache).join(format!("{info_hash}.torrent"))
}

/// Fișierul `.torrent` al unui magnet: întâi de la torrentul din sesiune (alt
/// episod, același film a doua oară), apoi de pe disc.
pub fn known(session: &Arc<Session>, cache: &Path, info_hash: &str) -> Option<Vec<u8>> {
    if let Some(bytes) = in_session(session, info_hash) {
        return Some(bytes);
    }
    std::fs::read(path(cache, info_hash)).ok()
}

fn in_session(session: &Arc<Session>, info_hash: &str) -> Option<Vec<u8>> {
    let hash = info_hash.parse().ok()?;
    let torrent = session.get(librqbit::api::TorrentIdOrHash::Hash(hash))?;
    let bytes = torrent
        .with_metadata(|meta| meta.torrent_bytes.to_vec())
        .ok()?;
    match bytes.is_empty() {
        true => None,
        false => Some(bytes),
    }
}

/// Păstrează lista dacă nu e deja pe disc; dacă e, doar o marchează folosită, ca
/// `metainfo_prune` să plece întâi de la cele uitate.
pub fn keep(cache: &Path, info_hash: &str, bytes: &[u8]) {
    let kept = path(cache, info_hash);
    match kept.exists() {
        true => touch(&kept),
        false => save(cache, info_hash, bytes),
    }
}

/// Numără scrierile, ca fiecare să aibă fișierul ei temporar.
static WRITES: AtomicU64 = AtomicU64::new(0);

/// Scrie fișierul (îl înlocuiește pe cel vechi) printr-unul temporar, ca o oprire la
/// jumătate să nu lase un `.torrent` stricat. Numele temporar e unic: două „Redă”
/// pe același magnet scriu în același timp, iar un nume comun le-ar amesteca.
pub fn save(cache: &Path, info_hash: &str, bytes: &[u8]) {
    let final_path = path(cache, info_hash);
    let write = WRITES.fetch_add(1, Ordering::Relaxed);
    let name = format!("{info_hash}.{}-{write}.tmp", std::process::id());
    let temporary = pieces::folder(cache).join(name);
    let written = std::fs::create_dir_all(pieces::folder(cache))
        .and_then(|()| std::fs::write(&temporary, bytes))
        .and_then(|()| std::fs::rename(&temporary, &final_path));
    if let Err(error) = written {
        let _ = std::fs::remove_file(&temporary);
        eprintln!(
            "noctura-torrent: nu pot păstra {}: {error}",
            final_path.display()
        );
    }
}
