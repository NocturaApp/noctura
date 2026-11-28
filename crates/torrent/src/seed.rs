//! Ce se întâmplă cu torrentul după ce se închide playerul (PLAN.md, secțiunea 7):
//! - neterminat: se pune pe pauză, cu tot ce s-a descărcat păstrat pe disc, ca la
//!   „Redă” data viitoare să pornească imediat de unde era;
//! - terminat: mai trimite altora până la raport 1.0 sau cel mult o oră, apoi pauză.
//!
//! Seed-ul trăiește doar cât e aplicația deschisă: e un task pe runtime-ul
//! motorului, care dispare odată cu procesul.

use std::sync::Arc;
use std::time::Duration;

use librqbit::ManagedTorrent;

use crate::clean::clean;
use crate::shared::Shared;

/// Cât de des verificăm raportul în timpul seed-ului.
const CHECK_EVERY: Duration = Duration::from_secs(15);
/// Raportul țintă: am trimis altora cât am primit.
const TARGET_RATIO: f64 = 1.0;

pub async fn release(shared: Shared, info_hash: String) {
    let still_open = shared.uses().stop_playing(&info_hash);
    if still_open {
        return;
    }
    let Some(torrent) = shared.find(&info_hash) else {
        shared.update_upload_limit();
        return;
    };
    let seed_for = shared.policy().seed_for;
    if torrent.stats().finished
        && let Some(seed_for) = seed_for
    {
        let ticket = shared.uses().seed(&info_hash);
        shared.update_upload_limit();
        eprintln!("noctura-torrent: {info_hash} e gata, trimite altora cel mult {seed_for:?}");
        let ours = seed(&shared, &torrent, &info_hash, ticket, seed_for).await;
        // Între timp filmul a pornit din nou: torrentul e iar al playerului.
        if !ours {
            return;
        }
        shared.uses().forget(&info_hash);
    }
    pause(&shared, &torrent, &info_hash).await;
    shared.update_upload_limit();
    clean(&shared).await;
}

/// Trimite altora până la raportul țintă sau până trece `seed_for`, ce vine primul.
/// Dă `false` dacă între timp filmul a pornit din nou și seed-ul nu mai e al nostru.
async fn seed(
    shared: &Shared,
    torrent: &ManagedTorrent,
    info_hash: &str,
    ticket: u64,
    seed_for: Duration,
) -> bool {
    let mut waited = Duration::ZERO;
    while waited < seed_for {
        if !shared.uses().still_seeding(info_hash, ticket) {
            return false;
        }
        if ratio(torrent) >= TARGET_RATIO {
            break;
        }
        let step = CHECK_EVERY.min(seed_for - waited);
        tokio::time::sleep(step).await;
        waited += step;
    }
    shared.uses().still_seeding(info_hash, ticket)
}

/// Cât am trimis altora față de mărimea filmului (doar fișierele alese).
fn ratio(torrent: &ManagedTorrent) -> f64 {
    let stats = torrent.stats();
    match stats.total_bytes {
        0 => 0.,
        total => stats.uploaded_bytes as f64 / total as f64,
    }
}

pub async fn pause(shared: &Shared, torrent: &Arc<ManagedTorrent>, info_hash: &str) {
    if torrent.is_paused() {
        return;
    }
    match shared.session.pause(torrent).await {
        Ok(()) => eprintln!("noctura-torrent: {info_hash} e pe pauză"),
        Err(error) => eprintln!("noctura-torrent: nu pot pune pe pauză {info_hash}: {error:#}"),
    }
}
