//! Rețeaua ca parte din `Noctura` (PLAN.md, secțiunea 5). La câteva secunde:
//! - un mod nou ales în Setări se aplică: motorul de torrent și clientul web pornesc
//!   din nou pe drumul nou. Nu la fiecare literă tastată, ci după ce ieși din Setări
//!   (sau din configurare) și doar cu playerul închis, ca filmul să nu se rupă;
//! - la fel un folder nou pentru filme: doar motorul pornește din nou, în el;
//! - fără motor, pentru că VPN-ul lipsea, încercăm din nou să-l pornim;
//! - după o cădere a VPN-ului, motorul cere o sesiune nouă (vezi `watch.rs` din
//!   noctura-torrent); o facem când playerul e închis;
//! - cu playerul deschis și kill switch-ul pornit, playerul spune de ce s-a oprit.
//!
//! Repornirea oprește și seed-ul în curs; e mai simplu și mai sigur decât să mutăm
//! o sesiune librqbit pe alt drum în timp ce merge.

use std::time::Duration;

use gpui::Context;
use noctura_torrent::{Network, Protection, Route};

use crate::lang::tr;
use crate::net_state::UNPROTECTED_NOTICE;
use crate::noctura::{Noctura, Screen};

const CHECK_EVERY: Duration = Duration::from_secs(3);

impl Noctura {
    /// Bucla verificărilor; se oprește singură odată cu fereastra.
    pub fn watch_network(cx: &mut Context<Self>) {
        cx.spawn(async move |noctura, cx| {
            loop {
                cx.background_executor().timer(CHECK_EVERY).await;
                // `route` e un proces separat: pe firul ferestrei, așteptarea lui oprea
                // desenul la fiecare 3 secunde și scroll-ul sărea un cadru.
                cx.background_executor()
                    .spawn(async { crate::vpn_auto::search() })
                    .await;
                if noctura
                    .update(cx, |noctura, cx| noctura.check_network(cx))
                    .is_err()
                {
                    return;
                }
            }
        })
        .detach();
    }

    fn check_network(&mut self, cx: &mut Context<Self>) {
        // Un VPN reconectat poate primi alt `utunN` (căutat de buclă, în fundal):
        // drumul „automat” se schimbă atunci și motorul pornește din nou pe el.
        let wanted = self.prefs.network();
        let choosing = matches!(self.screen, Screen::Settings | Screen::Setup);
        let idle = self.player.is_none();
        let folder = self.prefs.cache_folder.text.trim() != self.cache_dir.choice;
        if wanted != self.network && idle && !choosing {
            eprintln!("noctura: mod de rețea nou: {:?}", wanted.route);
            self.apply_network(wanted, cx);
        } else if folder && idle && !choosing {
            self.apply_folder(cx);
        } else if self.torrents.is_none() && idle && is_vpn(&self.network) {
            self.try_vpn_again(cx);
        } else if self.protection() == Protection::NeedsRestart && idle {
            self.restart_after_drop(cx);
        }
        if let Some(web) = &mut self.web {
            web.follow(&self.network);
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

    /// Kill switch-ul a oprit filmul din player: mesajul spune de ce stă pe loc.
    fn warn_player(&mut self) {
        let stopped = self.network.kill_switch && is_vpn(&self.network) && self.unprotected();
        if let Some(player) = &mut self.player
            && stopped
            && player.torrent.is_some()
        {
            player.notice = Some(tr(UNPROTECTED_NOTICE).to_string());
        }
    }
}

fn is_vpn(network: &Network) -> bool {
    matches!(network.route, Route::Interface(_))
}
