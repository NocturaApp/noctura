//! Curățenia cache-ului (PLAN.md, secțiunea 6), pe runtime-ul motorului: citește
//! folderul, alege ce pleacă (`cache_pick`), scoate torrentul din librqbit și abia
//! apoi îi șterge fișierele. Citirea și ștergerea merg pe un fir de blocare al lui
//! tokio, pentru că un folder mare se parcurge greu; fereastra nu așteaptă nimic.
//!
//! „Golește cache-ul” din Setări (`clear`) folosește aceeași curățenie, dar ca la
//! „Șterge după vizionare”: pleacă tot, în afară de „Păstrează” și ce e în folosință.
//!
//! Istoricul nu se atinge: un film șters rămâne în „Continuă vizionarea”, iar la
//! „Redă” torrentul pornește din nou (PLAN.md, secțiunea 8).

use std::path::Path;

use librqbit::api::TorrentIdOrHash;

use crate::cache_pick::{CacheMode, Policy, pick};
use crate::cache_scan::{remove, scan};
use crate::shared::Shared;
use crate::space::free_bytes;

const MB: u64 = 1024 * 1024;

/// Curățenia după alegerile din Setări, de exemplu după un film.
pub async fn clean(shared: &Shared) {
    sweep(shared, shared.policy()).await;
}

/// „Golește cache-ul”: ca după vizionare, oricare ar fi modul ales.
pub async fn clear(shared: &Shared) {
    let mut policy = shared.policy();
    policy.cache = CacheMode::AfterWatch;
    sweep(shared, policy).await;
}

async fn sweep(shared: &Shared, policy: Policy) {
    let mut safe = policy.keep.clone();
    safe.extend(names_in_use(shared));
    let folder = shared.folder.clone();
    let doomed = tokio::task::spawn_blocking(move || choose(&folder, &policy, &safe)).await;
    let doomed = match doomed {
        Ok(doomed) => doomed,
        Err(error) => {
            eprintln!("noctura-torrent: curățenia cache-ului a căzut: {error}");
            return;
        }
    };
    for name in doomed {
        forget(shared, &name).await;
        let path = shared.folder.join(&name);
        let removed = tokio::task::spawn_blocking(move || remove(&path)).await;
        match removed {
            Ok(Ok(())) => eprintln!("noctura-torrent: am șters din cache {name}"),
            Ok(Err(error)) => eprintln!("noctura-torrent: nu pot șterge {name}: {error}"),
            Err(error) => eprintln!("noctura-torrent: nu pot șterge {name}: {error}"),
        }
    }
}

/// Citește folderul și alege ce pleacă; rulează pe un fir de blocare.
fn choose(folder: &Path, policy: &Policy, safe: &[String]) -> Vec<String> {
    // Fără spațiul liber rămâne doar limita aleasă; cu 0 am șterge degeaba.
    let free = free_bytes(folder).unwrap_or(u64::MAX);
    let entries = scan(folder);
    let mut used = 0;
    for entry in &entries {
        used += entry.bytes;
    }
    let doomed = pick(entries, policy.cache, free, safe);
    // Un rând în jurnal la fiecare curățenie, ca regula să se poată verifica.
    eprintln!(
        "noctura-torrent: cache {} MB, liber {} MB, {:?}, păstrate {safe:?}, de șters {doomed:?}",
        used / MB,
        free / MB,
        policy.cache
    );
    doomed
}

/// Intrările din cache ale torentelor care rulează sau încă trimit altora.
fn names_in_use(shared: &Shared) -> Vec<String> {
    let hashes = shared.uses().hashes();
    let mut names = Vec::new();
    for hash in hashes {
        let Some(torrent) = shared.find(&hash) else {
            continue;
        };
        if let Some(name) = shared.entry_of(&torrent) {
            names.push(name);
        }
    }
    names
}

/// Scoate din sesiune torentele din intrarea `name`, fără să le șteargă fișierele
/// (le ștergem noi, cu tot folderul); un torrent fără fișiere nu mai are ce trimite.
async fn forget(shared: &Shared, name: &str) {
    for torrent in shared.torrents() {
        if shared.entry_of(&torrent).as_deref() != Some(name) {
            continue;
        }
        let id = TorrentIdOrHash::Id(torrent.id());
        if let Err(error) = shared.session.delete(id, false).await {
            eprintln!("noctura-torrent: nu pot scoate {name} din sesiune: {error:#}");
        }
    }
}
