//! De unde citim filmul la o cerere a playerului: din torrent (bucățile vin de la
//! peers și rămân pe disc) sau din sursa web a torrentului, când niciun peer nu e
//! conectat. Torrentul rămâne pornit și în al doilea caz, ca la un salt ulterior
//! să poată prelua el, dacă între timp a găsit peers.
//!
//! La deschidere așteptăm cel mult `PEER_WAIT` primii peers, și doar când există
//! o sursă web: mpv citește filmul dintr-o singură cerere până la primul salt, deci
//! sursa primei cereri rămâne. Fără așteptare, un film de pe Internet Archive cu
//! peers mergea tot pe sursa web, de două ori mai încet (8 s → 15,6 s, decembrie
//! 2026); un film fără peers pierde cel mult `PEER_WAIT`.

use std::time::Duration;

use librqbit::ManagedTorrent;

use crate::stats::read;

/// Cât așteptăm primii peers. Era 5 s: prea mult pentru filmele care au doar sursă
/// web, iar peers care există apar de obicei mai repede.
const PEER_WAIT: Duration = Duration::from_secs(2);
const PEER_POLL: Duration = Duration::from_millis(100);

/// Torrentul poate da filmul: are peers sau l-a descărcat deja tot.
pub fn from_peers(torrent: &ManagedTorrent, file_index: usize) -> bool {
    let stats = read(torrent, file_index);
    stats.peers > 0 || stats.done >= 1.
}

/// Așteaptă puțin primii peers, ca prima cerere a playerului să meargă la torrent
/// dacă se poate, nu direct la sursa web.
pub async fn wait_for_peers(torrent: &ManagedTorrent, file_index: usize) {
    let mut waited = Duration::ZERO;
    while waited < PEER_WAIT && !from_peers(torrent, file_index) {
        tokio::time::sleep(PEER_POLL).await;
        waited += PEER_POLL;
    }
}
