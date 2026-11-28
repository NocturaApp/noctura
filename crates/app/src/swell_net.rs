//! Rețeaua ca parte din `Swell` (PLAN.md, secțiunea 5). La câteva secunde:
//! - un mod nou ales în Setări se aplică: motorul de torrent și clientul web pornesc
//!   din nou pe drumul nou. Nu la fiecare literă tastată, ci după ce ieși din Setări
//!   (sau din configurare) și doar cu playerul închis, ca filmul să nu se rupă;
//! - fără motor, pentru că VPN-ul lipsea, încercăm din nou să-l pornim;
//! - după o cădere a VPN-ului, motorul cere o sesiune nouă (vezi `watch.rs` din
//!   swell-torrent); o facem când playerul e închis;
//! - cu playerul deschis și kill switch-ul pornit, playerul spune de ce s-a oprit.
//!
//! Repornirea oprește și seed-ul în curs; e mai simplu și mai sigur decât să mutăm
//! o sesiune librqbit pe alt drum în timp ce merge.

use std::time::Duration;

use gpui::Context;
use swell_torrent::{Engine, Network, Protection, Route, cache_folder};

use crate::net_state::{UNPROTECTED_NOTICE, start_torrents};
use crate::swell::{Screen, Swell};
use crate::web::Web;

const CHECK_EVERY: Duration = Duration::from_secs(3);

impl Swell {
    /// Bucla verificărilor; se oprește singură odată cu fereastra.
    pub fn watch_network(cx: &mut Context<Self>) {
        cx.spawn(async move |swell, cx| {
            loop {
                cx.background_executor().timer(CHECK_EVERY).await;
                if swell.update(cx, |swell, cx| swell.check_network(cx)).is_err() {
                    return;
                }
            }
        })
        .detach();
    }

    fn check_network(&mut self, cx: &mut Context<Self>) {
        let wanted = self.prefs.network();
        let choosing = matches!(self.screen, Screen::Settings | Screen::Setup);
        let idle = self.player.is_none();
        if wanted != self.network && idle && !choosing {
            eprintln!("swell: mod de rețea nou: {:?}", wanted.route);
            self.apply_network(wanted, cx);
        } else if self.torrents.is_none() && idle && is_vpn(&self.network) {
            self.try_vpn_again();
        } else if self.protection() == Protection::NeedsRestart && idle {
            self.restart_after_drop();
        }
        self.warn_player();
        // Semnul din player și fila Confidențialitate citesc starea la desen; redesenăm
        // doar când s-a schimbat, nu la fiecare verificare.
        let now = self.protection();
        if now != self.protection_seen {
            self.protection_seen = now;
            cx.notify();
        }
    }

    /// Mod nou: motor și client web noi; rândurile de pe Acasă se caută din nou.
    fn apply_network(&mut self, network: Network, cx: &mut Context<Self>) {
        if let Some(old) = self.torrents.take() {
            old.stop();
        }
        if let Some(old) = self.web.take() {
            old.runtime.shutdown_background();
        }
        self.torrents = start_torrents(&network);
        self.web = Web::start(&network);
        self.network = network;
        self.clean_cache();
        self.load_home(cx);
    }

    /// VPN-ul lipsea la pornire; când apare, motorul pornește legat de el.
    fn try_vpn_again(&mut self) {
        if let Ok(engine) = Engine::start(cache_folder(), &self.network) {
            eprintln!("swell: VPN-ul e conectat, torentele pot porni");
            self.torrents = Some(engine);
            self.clean_cache();
        }
    }

    /// Doar după ce VPN-ul a revenit: cât lipsește, motorul rămâne oprit, pe pauză.
    fn restart_after_drop(&mut self) {
        if let Some(old) = self.torrents.take() {
            old.stop();
        }
        eprintln!("swell: VPN-ul a revenit, pornesc torentele din nou");
        self.torrents = start_torrents(&self.network);
        self.clean_cache();
    }

    /// Kill switch-ul a oprit filmul din player: mesajul spune de ce stă pe loc.
    fn warn_player(&mut self) {
        let stopped = self.network.kill_switch && is_vpn(&self.network) && self.unprotected();
        if let Some(player) = &mut self.player
            && stopped
            && player.torrent.is_some()
        {
            player.notice = Some(UNPROTECTED_NOTICE);
        }
    }
}

fn is_vpn(network: &Network) -> bool {
    matches!(network.route, Route::Interface(_))
}
