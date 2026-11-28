//! Adaugă un torrent și pregătește filmul din el. Întâi citim doar lista de fișiere
//! (`list_only`: pentru un link `.torrent` e o singură cerere HTTP, fără peers),
//! alegem filmul, apoi adăugăm torrentul cerând doar acel fișier.

use std::collections::HashSet;
use std::sync::Arc;

use anyhow::bail;
use librqbit::{
    AddTorrent, AddTorrentOptions, AddTorrentResponse, ListOnlyResponse, ManagedTorrent, Session,
};

use crate::files::{TorrentFile, list, pick_video};
use crate::source::wait_for_peers;
use crate::webseed::{WebSeeds, file_url};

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

/// `source` e un link `.torrent` (http/https) sau un magnet; `hint`, vezi `pick_video`.
pub async fn open(
    session: &Arc<Session>,
    webseeds: &WebSeeds,
    source: &str,
    hint: Option<&str>,
    port: u16,
) -> anyhow::Result<Opened> {
    let only_list = AddTorrentOptions {
        list_only: true,
        ..Default::default()
    };
    let listed = match session
        .add_torrent(AddTorrent::from_url(source), Some(only_list))
        .await?
    {
        AddTorrentResponse::ListOnly(listed) => listed,
        _ => bail!("librqbit nu a dat lista de fișiere pentru {source}"),
    };
    let files = list(&listed.info);
    let Some(film) = pick_video(&files, hint) else {
        bail!("niciun fișier video în {source}");
    };
    let webseed = web_address(&listed, film);
    let torrent = AddTorrent::from_bytes(listed.torrent_bytes);
    let torrent = add_only(session, torrent, film.index).await?;
    // Până la capăt, librqbit verifică ce există deja pe disc din descărcări vechi.
    torrent.wait_until_initialized().await?;
    let info_hash = torrent.info_hash().as_string();
    if let Some(webseed) = &webseed {
        let key = format!("{info_hash}/{}", film.index);
        if let Ok(mut known) = webseeds.lock() {
            known.insert(key, webseed.clone());
        }
        wait_for_peers(&torrent, film.index).await;
    }
    Ok(Opened {
        url: format!("http://127.0.0.1:{port}/stream/{info_hash}/{}", film.index),
        info_hash,
        file_index: film.index,
        file_name: film.name.clone(),
        len: film.len,
        webseed,
    })
}

fn web_address(listed: &ListOnlyResponse, film: &TorrentFile) -> Option<String> {
    let name = listed.info.name()?;
    let single_file = listed.info.info().length.is_some();
    file_url(&listed.torrent_bytes, &name, &film.name, single_file)
}

/// Adaugă torrentul cu un singur fișier ales. Dacă era deja adăugat (alt episod din
/// același torrent, sau același film a doua oară), doar adăugăm fișierul la cele alese.
async fn add_only(
    session: &Arc<Session>,
    torrent: AddTorrent<'_>,
    index: usize,
) -> anyhow::Result<Arc<ManagedTorrent>> {
    let options = AddTorrentOptions {
        only_files: Some(vec![index]),
        // Fișierele stau în folderul nostru de cache: le refolosim, nu le refuzăm.
        overwrite: true,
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
