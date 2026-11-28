//! Torentele din sesiune, pentru meniul de descărcări al aplicației: numele, cât
//! s-a descărcat din ce am ales, viteza și ce face fiecare acum. Sesiunea ține doar
//! torentele pornite de la deschiderea aplicației (cele vechi stau doar în cache),
//! deci lista e scurtă. Cifrele sunt contoare ieftine, citite la cerere.

use librqbit::ManagedTorrent;

use crate::engine::Engine;
use crate::seed::pause;
use crate::shared::Shared;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Doing {
    /// E deschis în player.
    Playing,
    /// S-a terminat și mai trimite altora o vreme (`seed.rs`).
    Seeding,
    /// Pe pauză, cu ce s-a descărcat păstrat pe disc.
    Paused,
    /// Pornit, dar nu din player: de exemplu, pregătit dinainte pentru capitolul următor.
    Busy,
}

pub struct Download {
    pub info_hash: String,
    pub name: String,
    /// Cât s-a descărcat din fișierele alese, între 0 și 1.
    pub done: f64,
    /// Vitezele, în MiB pe secundă.
    pub download_mib: f64,
    pub upload_mib: f64,
    pub doing: Doing,
}

impl Engine {
    pub fn downloads(&self) -> Vec<Download> {
        let mut list = Vec::new();
        for torrent in self.shared.torrents() {
            list.push(read(&self.shared, &torrent));
        }
        list
    }

    /// Oprește seed-ul unui torrent terminat: îl pune pe pauză acum, nu după o oră.
    /// Un torrent din player nu se atinge; îl eliberează playerul la ieșire.
    pub fn stop_seeding(&self, info_hash: &str) {
        let shared = self.shared.clone();
        let info_hash = info_hash.to_string();
        self.runtime.spawn(async move {
            if !shared.uses().is_seeding(&info_hash) {
                return;
            }
            // Fără bon, bucla de seed vede că nu mai e a ei și se oprește singură.
            shared.uses().forget(&info_hash);
            if let Some(torrent) = shared.find(&info_hash) {
                pause(&shared, &torrent, &info_hash).await;
            }
            shared.update_upload_limit();
        });
    }
}

fn read(shared: &Shared, torrent: &ManagedTorrent) -> Download {
    let info_hash = torrent.info_hash().as_string();
    let stats = torrent.stats();
    let (download_mib, upload_mib) = match &stats.live {
        Some(live) => (live.download_speed.mbps, live.upload_speed.mbps),
        None => (0., 0.),
    };
    let done = match stats.total_bytes {
        0 => 0.,
        total => stats.progress_bytes as f64 / total as f64,
    };
    let uses = shared.uses();
    let doing = match (uses.is_playing(&info_hash), uses.is_seeding(&info_hash)) {
        (true, _) => Doing::Playing,
        (false, true) => Doing::Seeding,
        (false, false) if torrent.is_paused() => Doing::Paused,
        (false, false) => Doing::Busy,
    };
    Download {
        name: torrent.name().unwrap_or_else(|| info_hash.clone()),
        info_hash,
        done,
        download_mib,
        upload_mib,
        doing,
    }
}
