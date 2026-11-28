//! Motorul: sesiunea librqbit și serverul local, pe un runtime tokio propriu, cu
//! firele lui de fundal, pentru că GPUI nu folosește tokio. Aplicația vede doar
//! funcții obișnuite, fără `async`; ce durează (rețeaua) vine înapoi pe un canal.

use std::path::PathBuf;
use std::str::FromStr;
use std::sync::Arc;

use futures::channel::oneshot;
use librqbit::Session;
use librqbit::api::TorrentIdOrHash;
use librqbit::dht::Id20;
use tokio::runtime::Runtime;

use crate::add::{Opened, open};
use crate::network::session_options;
use crate::server;
use crate::stats::{Stats, read};
use crate::webseed::WebSeeds;

pub struct Engine {
    runtime: Runtime,
    session: Arc<Session>,
    webseeds: WebSeeds,
    port: u16,
}

/// Unde se descarcă filmele: `Swell/cache` în folderul de date al aplicației
/// (pe macOS, ~/Library/Application Support/Swell/cache).
pub fn cache_folder() -> PathBuf {
    let data = dirs::data_dir().unwrap_or_else(std::env::temp_dir);
    data.join("Swell").join("cache")
}

impl Engine {
    /// Pornește sesiunea și serverul. Nu iese în rețea (fără DHT și fără port
    /// deschis), deci durează câteva milisecunde și se poate chema de pe firul ferestrei.
    pub fn start(folder: PathBuf) -> anyhow::Result<Engine> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .thread_name("swell-torrent")
            .enable_all()
            .build()?;
        std::fs::create_dir_all(&folder)?;
        let session = runtime.block_on(Session::new_with_opts(folder, session_options()))?;
        let webseeds = WebSeeds::default();
        let port = runtime.block_on(server::start(session.clone(), webseeds.clone()))?;
        Ok(Engine {
            runtime,
            session,
            webseeds,
            port,
        })
    }

    /// Pornește torrentul de la `source` (link `.torrent` sau magnet) și alege filmul
    /// din el. Răspunsul vine pe canal după ce torrentul e pregătit, de obicei în câteva
    /// secunde; primele bucăți se descarcă abia când playerul începe să citească.
    pub fn open(
        &self,
        source: &str,
        hint: Option<&str>,
    ) -> oneshot::Receiver<anyhow::Result<Opened>> {
        let (answer, receiver) = oneshot::channel();
        let session = self.session.clone();
        let webseeds = self.webseeds.clone();
        let source = source.to_string();
        let hint = hint.map(str::to_string);
        let port = self.port;
        self.runtime.spawn(async move {
            let opened = open(&session, &webseeds, &source, hint.as_deref(), port).await;
            // Dacă playerul s-a închis între timp, nu mai ascultă nimeni; e în regulă.
            let _ = answer.send(opened);
        });
        receiver
    }

    /// Cifrele pentru panoul de detalii; `None` dacă torrentul nu (mai) e în sesiune.
    pub fn stats(&self, info_hash: &str, file_index: usize) -> Option<Stats> {
        let hash = Id20::from_str(info_hash).ok()?;
        let torrent = self.session.get(TorrentIdOrHash::Hash(hash))?;
        Some(read(&torrent, file_index))
    }
}
