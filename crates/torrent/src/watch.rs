//! Kill switch-ul (PLAN.md, secțiunile 5 și 7): la câteva secunde verificăm dacă
//! interfața VPN sau proxy-ul merg. Când VPN-ul cade și kill switch-ul e pornit,
//! toate torentele se pun pe pauză, inclusiv seed-ul, iar `open` refuză torente
//! noi (vezi `Guard::blocked`) până la o sesiune nouă.
//!
//! De ce nu reluăm singuri torentele când VPN-ul revine: librqbit a legat sesiunea
//! de numărul interfeței de la pornire, iar o interfață refăcută (de exemplu un
//! `utun` nou) primește alt număr. Starea devine `NeedsRestart`, iar aplicația
//! pornește motorul din nou când playerul e închis. O adresă IP nouă pe aceeași
//! interfață nu contează: legăm de interfață, nu de adresă, deci traficul tot prin
//! VPN pleacă.

use std::time::Duration;

use crate::guard::Protection;
use crate::health::healthy;
use crate::network::Route;
use crate::seed::pause;
use crate::shared::Shared;

const CHECK_EVERY: Duration = Duration::from_secs(3);

/// Bucla trăiește cât runtime-ul motorului; în modul direct nu e pornită.
pub async fn watch(shared: Shared, route: Route) {
    loop {
        let before = shared.guard.get();
        let now = next_state(before, healthy(&route).await, &route);
        if now != before {
            shared.guard.set(now);
            eprintln!("noctura-torrent: protecția trece din {before:?} în {now:?}");
        }
        // La fiecare verificare, nu doar la cădere: un torrent pornit chiar în
        // clipa căderii se oprește și el, cel târziu la verificarea următoare.
        if shared.guard.blocked() {
            pause_all(&shared).await;
        }
        tokio::time::sleep(CHECK_EVERY).await;
    }
}

fn next_state(before: Protection, healthy: bool, route: &Route) -> Protection {
    let interface = matches!(route, Route::Interface(_));
    match (healthy, before) {
        (false, _) => Protection::Down,
        (true, Protection::Down) if interface => Protection::NeedsRestart,
        (true, Protection::NeedsRestart) => Protection::NeedsRestart,
        (true, _) => Protection::Protected,
    }
}

async fn pause_all(shared: &Shared) {
    for torrent in shared.torrents() {
        let info_hash = torrent.info_hash().as_string();
        pause(shared, &torrent, &info_hash).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_vpn_that_returns_needs_a_new_session() {
        let vpn = Route::Interface("wg0".to_string());
        assert_eq!(
            next_state(Protection::Protected, false, &vpn),
            Protection::Down
        );
        assert_eq!(
            next_state(Protection::Down, true, &vpn),
            Protection::NeedsRestart
        );
        assert_eq!(
            next_state(Protection::NeedsRestart, true, &vpn),
            Protection::NeedsRestart
        );
    }

    #[test]
    fn a_proxy_that_returns_is_fine_again() {
        let proxy = Route::Socks5("socks5://127.0.0.1:1080".to_string());
        assert_eq!(
            next_state(Protection::Down, true, &proxy),
            Protection::Protected
        );
    }
}
