//! Cifrele pentru panoul „Detalii stream” al playerului: câți peers avem, cât de
//! repede vine filmul și cât s-a descărcat din el. Le citim din librqbit la cerere;
//! sunt ieftine (doar contoare), deci se pot citi la fiecare cadru.

use librqbit::ManagedTorrent;

pub struct Stats {
    /// Peers cu care schimbăm date acum.
    pub peers: u32,
    /// Dintre ei, câți au tot torrentul.
    pub seeders: u32,
    /// Toți peers aflați de la trackere, inclusiv cei la care nu ne-am conectat.
    pub known: u32,
    /// Viteza de descărcare, în MiB pe secundă.
    pub download_mib: f64,
    /// Cât s-a descărcat din film, între 0 și 1.
    pub done: f64,
}

pub fn read(torrent: &ManagedTorrent, file_index: usize) -> Stats {
    let stats = torrent.stats();
    let mut result = Stats {
        peers: 0,
        seeders: 0,
        known: 0,
        download_mib: 0.,
        done: 0.,
    };
    if let Some(live) = &stats.live {
        let peers = &live.snapshot.peer_stats;
        result.peers = peers.live;
        result.seeders = peers.live_seeders;
        result.known = peers.seen;
        result.download_mib = live.download_speed.mbps;
    }
    result.done = file_done(torrent, &stats.file_progress, file_index);
    result
}

/// `file_progress` are octeții descărcați pentru fiecare fișier; îi împărțim la mărimea filmului.
fn file_done(torrent: &ManagedTorrent, progress: &[u64], file_index: usize) -> f64 {
    let Some(have) = progress.get(file_index) else {
        return 0.;
    };
    let len = torrent.with_metadata(|metadata| match metadata.file_infos.get(file_index) {
        Some(file) => file.len,
        None => 0,
    });
    match len {
        Ok(len) if len > 0 => *have as f64 / len as f64,
        _ => 0.,
    }
}
