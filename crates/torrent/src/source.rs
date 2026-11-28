//! De unde citim filmul la o cerere a playerului: din torrent (bucățile vin de la
//! peers și rămân pe disc) sau din sursa web a torrentului, când niciun peer nu e
//! conectat. Torrentul rămâne pornit și în al doilea caz, ca la un salt ulterior
//! să poată prelua el, dacă între timp a găsit peers.

use std::time::Duration;

use librqbit::ManagedTorrent;

use crate::stats::read;

/// Cât așteptăm primii peers la deschidere. Cei care există apar de obicei în
/// câteva secunde; mai mult ar întârzia degeaba filmele care au doar sursă web.
const PEER_WAIT: Duration = Duration::from_secs(5);
const PEER_POLL: Duration = Duration::from_millis(250);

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
