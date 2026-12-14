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

use std::path::{Path, PathBuf};

use librqbit::api::TorrentIdOrHash;

use crate::cache_pick::{CacheMode, Policy, pick};
use crate::cache_scan::{remove, scan};
use crate::metainfo_prune::prune;
use crate::pieces;
use crate::shared::Shared;
use crate::space::free_bytes;

const MB: u64 = 1024 * 1024;

/// O singură curățenie odată. Ieșirea din player și pauza seed-urilor o pornesc
/// aproape deodată; două curățenii în paralel alegeau aceleași filme, iar a doua
/// scria în jurnal că nu le poate șterge, fiindcă le ștersese deja prima.
static ONE_AT_A_TIME: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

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
    let _turn = ONE_AT_A_TIME.lock().await;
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
        drop_entry(shared, &name).await;
    }
}

/// Șterge o intrare din cache: întâi fișierele, apoi torrentul din sesiune.
/// librqbit închide fișierele abia când scoatem torrentul. Pe un disc fără fișiere
/// rare (HFS+, des folosit pe discurile externe), închiderea scrie zerouri în tot ce
/// lipsea din film: aproape un minut de disc ocupat la 6,5 GB, chiar când pornește
/// filmul următor. Un fișier deja șters se închide pe loc. Pe Windows un fișier
/// deschis nu se poate șterge, așa că acolo mai încercăm o dată, după.
async fn drop_entry(shared: &Shared, name: &str) {
    let path = shared.folder.join(name);
    let early = delete(path.clone()).await;
    forget(shared, name).await;
    let removed = match early {
        Ok(()) => Ok(()),
        Err(_) => delete(path).await,
    };
    match removed {
        Ok(()) => eprintln!("noctura-torrent: am șters din cache {name}"),
        Err(error) => eprintln!("noctura-torrent: nu pot șterge {name}: {error}"),
    }
}

/// `remove` pe un fir de blocare: un folder mare se șterge greu.
async fn delete(path: PathBuf) -> std::io::Result<()> {
    match tokio::task::spawn_blocking(move || remove(&path)).await {
        Ok(result) => result,
        Err(error) => Err(std::io::Error::other(error)),
    }
}

/// Citește folderul și alege ce pleacă; rulează pe un fir de blocare.
fn choose(folder: &Path, policy: &Policy, safe: &[String]) -> Vec<String> {
    // Fără spațiul liber rămâne doar limita aleasă; cu 0 am șterge degeaba.
    let free = free_bytes(folder).unwrap_or(u64::MAX);
    prune(folder);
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
        pieces::forget(&shared.folder, &torrent.info_hash().as_string());
    }
}
