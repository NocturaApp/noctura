//! Adaugă un torrent și pregătește filmul din el. Întâi citim doar lista de fișiere
//! (`list_only`: pentru un link `.torrent` e o singură cerere HTTP, fără peers),
//! alegem filmul, apoi adăugăm torrentul cerând doar acel fișier.
//!
//! Torrentul se adaugă pe pauză: librqbit verifică întâi ce e deja pe disc, iar noi
//! aflăm cât mai lipsește din film. Doar dacă încape (vezi `space.rs`) pornește
//! descărcarea; altfel rămâne pe pauză și playerul primește eroarea `NoSpace`.
//! Cu kill switch-ul pornit și VPN-ul căzut, eroarea e `Unprotected`.

use std::collections::HashSet;
use std::sync::Arc;

use anyhow::bail;
use librqbit::{
    AddTorrent, AddTorrentOptions, AddTorrentResponse, ListOnlyResponse, ManagedTorrent, Session,
};

use crate::cache_scan::touch;
use crate::episode_pick::pick_episode;
use crate::files::{TorrentFile, list, pick_index, pick_video};
use crate::guard::Unprotected;
use crate::seed::release;
use crate::shared::Shared;
use crate::source::wait_for_peers;
use crate::space::check_room;
use crate::webseed::file_url;

/// Filmul gata de redat: `url` e adresa locală pe care o deschide playerul.
pub struct Opened {
    pub url: String,
    pub info_hash: String,
    pub file_index: usize,
    pub file_name: String,
    pub len: u64,
    /// Adresa sursei web a filmului, dacă torrentul are una.
    pub webseed: Option<String>,
}

/// Care fișier din torrent se redă.
#[derive(Clone, Debug, PartialEq)]
pub enum Pick {
    /// Cel mai mare video, eventual doar dintre cele cu bucata asta în nume (`pick_video`).
    Largest(Option<String>),
    /// Fișierul cu indexul dat (`fileIdx` de la un add-on, vezi `pick_index`).
    Index(usize),
    /// Episodul dintr-un pachet de sezon, găsit după nume (`episode_pick.rs`).
    Episode { season: u32, episode: u32 },
}

/// `source` e un link `.torrent` (http/https) sau un magnet.
/// Torrentul e „în folosință” de cum îi știm infohash-ul, ca o curățenie a cache-ului
/// pornită chiar acum să nu-i șteargă folderul; după o eroare, nu mai e.
pub async fn open(shared: &Shared, source: &str, pick: &Pick) -> anyhow::Result<Opened> {
    // Kill switch: cât VPN-ul lipsește nu cerem nici măcar lista de fișiere.
    if shared.guard.blocked() {
        return Err(Unprotected.into());
    }
    let listed = list_files(&shared.session, source).await?;
    let files = list(&listed.info);
    let picked = match pick {
        Pick::Largest(hint) => pick_video(&files, hint.as_deref()),
        Pick::Index(index) => pick_index(&files, *index),
        Pick::Episode { season, episode } => pick_episode(&files, *season, *episode),
    };
    let Some(film) = picked else {
        bail!("niciun fișier video în {source}");
    };
    let info_hash = listed.info_hash.as_string();
    shared.uses().play(&info_hash);
    shared.update_upload_limit();
    let prepared = prepare(shared, listed, film).await;
    if prepared.is_err() {
        release(shared.clone(), info_hash).await;
    }
    prepared
}

async fn list_files(session: &Arc<Session>, source: &str) -> anyhow::Result<ListOnlyResponse> {
    let only_list = AddTorrentOptions {
        list_only: true,
        ..Default::default()
    };
    match session
        .add_torrent(AddTorrent::from_url(source), Some(only_list))
        .await?
    {
        AddTorrentResponse::ListOnly(listed) => Ok(listed),
        _ => bail!("librqbit nu a dat lista de fișiere pentru {source}"),
    }
}

async fn prepare(
    shared: &Shared,
    listed: ListOnlyResponse,
    film: &TorrentFile,
) -> anyhow::Result<Opened> {
    let webseed = web_address(&listed, film);
    let torrent = AddTorrent::from_bytes(listed.torrent_bytes);
    let torrent = add_only(&shared.session, torrent, film.index).await?;
    // Până la capăt, librqbit verifică ce există deja pe disc din descărcări vechi.
    torrent.wait_until_initialized().await?;
    if let Some(name) = shared.entry_of(&torrent) {
        touch(&shared.folder.join(name));
    }
    let missing = film.len.saturating_sub(have(&torrent, film.index));
    check_room(&shared.folder, missing)?;
    // VPN-ul poate cădea cât librqbit verifica discul; atunci torrentul rămâne pe pauză.
    if shared.guard.blocked() {
        return Err(Unprotected.into());
    }
    if torrent.is_paused() {
        shared.session.unpause(&torrent).await?;
    }
    let info_hash = torrent.info_hash().as_string();
    if let Some(webseed) = &webseed {
        let key = format!("{info_hash}/{}", film.index);
        if let Ok(mut known) = shared.webseeds.lock() {
            known.insert(key, webseed.clone());
        }
        wait_for_peers(&torrent, film.index).await;
    }
    Ok(Opened {
        url: format!(
            "http://127.0.0.1:{}/stream/{info_hash}/{}",
            shared.port, film.index
        ),
        info_hash,
        file_index: film.index,
        file_name: film.name.clone(),
        len: film.len,
        webseed,
    })
}

/// Octeții din film care sunt deja pe disc.
pub(crate) fn have(torrent: &ManagedTorrent, index: usize) -> u64 {
    match torrent.stats().file_progress.get(index) {
        Some(bytes) => *bytes,
        None => 0,
    }
}

fn web_address(listed: &ListOnlyResponse, film: &TorrentFile) -> Option<String> {
    let name = listed.info.name()?;
    let single_file = listed.info.info().length.is_some();
    file_url(&listed.torrent_bytes, &name, &film.name, single_file)
}

/// Adaugă torrentul pe pauză, cu un singur fișier ales. Dacă era deja adăugat (alt
/// episod din același torrent, sau același film a doua oară), doar adăugăm fișierul
/// la cele alese; un torrent pus pe pauză la închiderea playerului rămâne așa.
async fn add_only(
    session: &Arc<Session>,
    torrent: AddTorrent<'_>,
    index: usize,
) -> anyhow::Result<Arc<ManagedTorrent>> {
    let options = AddTorrentOptions {
        only_files: Some(vec![index]),
        // Fișierele stau în folderul nostru de cache: le refolosim, nu le refuzăm.
        overwrite: true,
        paused: true,
        ..Default::default()
    };
    match session.add_torrent(torrent, Some(options)).await? {
        AddTorrentResponse::Added(_, torrent) => Ok(torrent),
        AddTorrentResponse::AlreadyManaged(_, torrent) => {
            let mut chosen = HashSet::from([index]);
            for old in torrent.only_files().unwrap_or_default() {
                chosen.insert(old);
            }
            session.update_only_files(&torrent, &chosen).await?;
            Ok(torrent)
        }
        AddTorrentResponse::ListOnly(_) => bail!("librqbit a răspuns doar cu lista"),
    }
}
