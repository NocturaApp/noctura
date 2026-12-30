//! Răspunsul motorului la „Redă”: filmul pornește în player, iar dacă torrentul nu
//! a putut porni, playerul arată de ce (loc pe disc, protecție, altă eroare).
//! Separat de `noctura_movie.rs`, care doar cere torrentul.

use gpui::Context;
use noctura_torrent::{FakeTorrent, NoSpace, Opened, RESERVE, Unprotected};

use crate::lang::tr;
use crate::settings_usage::gb;

use crate::net_state::UNPROTECTED_NOTICE;
use crate::noctura::Noctura;

impl Noctura {
    pub fn movie_ready(
        &mut self,
        visit: usize,
        link: &str,
        opened: anyhow::Result<Opened>,
        cx: &mut Context<Self>,
    ) {
        // Dacă între timp s-a ieșit din player, răspunsul nu mai are unde merge, dar
        // torrentul a pornit: îl eliberăm, altfel s-ar descărca mai departe degeaba.
        if self.visit != visit || self.player.is_none() {
            if let (Ok(opened), Some(engine)) = (&opened, &self.torrents) {
                engine.release(&opened.info_hash);
            }
            return;
        }
        self.learn_fakes();
        match opened {
            Ok(opened) => {
                self.start_movie(link, opened);
                self.keep_saving(cx);
                self.watch_fake(cx);
            }
            Err(error) => {
                // Dintr-o cursă pierdută de toți, eroarea poate fi a altui candidat.
                let fake = FakeTorrent::is(&error) || self.plays_fake();
                if !fake || !self.skip_fake(cx) {
                    self.movie_failed(error);
                }
            }
        }
        cx.notify();
    }

    /// Fără film rămâne imaginea titlului, cu un mesaj care spune de ce, în loc
    /// de un player care pare că se încarcă la nesfârșit.
    pub fn movie_failed(&mut self, error: anyhow::Error) {
        let Some(player) = &mut self.player else {
            return;
        };
        eprintln!(
            "noctura: nu pot porni torrentul pentru {}: {error:#}",
            player.item.name
        );
        player.video = None;
        // Un proxy care nu răspunde dă o eroare de conexiune obișnuită; tot protecția e de vină.
        let unprotected = Unprotected::is(&error) || self.unprotected();
        let notice = match (error.downcast_ref::<NoSpace>(), unprotected) {
            (Some(room), _) => no_room(room),
            (None, _) if FakeTorrent::is(&error) => tr(FAKE).to_string(),
            (None, true) => tr(UNPROTECTED_NOTICE).to_string(),
            (None, false) => {
                tr("Filmul nu a putut porni. Încearcă din nou puțin mai târziu.").to_string()
            }
        };
        if let Some(player) = &mut self.player {
            player.notice = Some(notice);
        }
    }
}

/// Pentru un torrent fals (`fake.rs` din noctura-torrent).
const FAKE: &str = "Sursa asta e falsă: are în ea altceva decât un film și poate fi periculoasă. Am oprit-o. Alege altă sursă.";

/// Cifrele adevărate: filmul se descarcă întreg pe disc cât îl vezi, deci
/// trebuie să încapă tot, plus rezerva lăsată sistemului (`RESERVE`).
fn no_room(room: &NoSpace) -> String {
    tr("Filmul are nevoie de {nevoie} pe disc, dar sunt liberi doar {liber}. Alege o variantă mai mică (de exemplu 1080p) sau fă loc pe disc.")
        .replace("{nevoie}", &gb(room.missing + RESERVE))
        .replace("{liber}", &gb(room.free))
}
