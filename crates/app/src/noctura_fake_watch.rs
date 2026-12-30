//! Filmul abia pornit, verificat încă o dată. Un fals se poate da de gol și după
//! lista de fișiere: motorul vede că nu e video (`fake_video.rs` din noctura-torrent)
//! sau playerul află că ține doar o parte din cât ar trebui, de obicei o reclamă
//! care te trimite să descarci ceva. Primul caz e sigur și îl oprim; al doilea poate
//! fi și o durată greșită în catalog, deci punem pauză și lăsăm omul să aleagă.

use std::time::Duration;

use gpui::Context;
use noctura_torrent::FakeTorrent;

use crate::catalog::Item;
use crate::lang::tr;
use crate::noctura::Noctura;

const CHECK_EVERY: Duration = Duration::from_secs(1);
/// Sub atâtea minute sunt scurtmetraje, cu durate scrise des greșit.
const FEATURE: u32 = 40;

const TOO_SHORT: &str = "Fișierul are doar {are} de minute, dar filmul ar trebui să aibă {trebuie}. Probabil e fals. Alege altă sursă sau apasă Redă ca să continui.";

impl Noctura {
    /// Durata scrisă în catalog, cât detaliile filmului sunt încă deschise. La
    /// episoade lipsește: acolo durata e adesea o medie pe tot serialul.
    pub fn catalog_minutes(&self, item: &Item) -> Option<u32> {
        let state = self.details.as_ref()?;
        if item.episode.is_some() || state.details.item.id != item.id {
            return None;
        }
        state.details.meta.as_ref()?.minutes
    }

    /// Verifică din secundă în secundă, până se știe sau până se iese din player.
    pub fn watch_fake(&self, cx: &mut Context<Self>) {
        let visit = self.visit;
        cx.spawn(async move |noctura, cx| {
            loop {
                cx.background_executor().timer(CHECK_EVERY).await;
                let done = noctura.update(cx, |noctura, cx| {
                    let done = noctura.visit != visit || noctura.check_fake();
                    if done {
                        cx.notify();
                    }
                    done
                });
                if !matches!(done, Ok(false)) {
                    return;
                }
            }
        })
        .detach();
    }

    /// `true` când nu mai e nimic de verificat.
    fn check_fake(&mut self) -> bool {
        self.learn_fakes();
        let Some(player) = &mut self.player else {
            return true;
        };
        let Some(opened) = &player.torrent else {
            return true;
        };
        if self.fakes.contains(&opened.info_hash.to_lowercase()) {
            let program = opened.file_name.clone();
            self.stop_fake(program);
            return true;
        }
        let real = player.duration();
        if real <= 0. {
            return false;
        }
        if let Some(minutes) = player.minutes
            && too_short(real, minutes)
        {
            if player.playing {
                player.toggle_play();
            }
            let text = tr(TOO_SHORT).replace("{are}", &format!("{:.0}", real / 60.));
            player.notice = Some(text.replace("{trebuie}", &minutes.to_string()));
        }
        true
    }

    /// Oprește și descărcarea, nu doar imaginea: din fals nu mai vrem nimic pe disc.
    fn stop_fake(&mut self, program: String) {
        if let (Some(engine), Some(player)) = (&self.torrents, &mut self.player)
            && let Some(opened) = player.torrent.take()
        {
            engine.release(&opened.info_hash);
        }
        self.movie_failed(FakeTorrent { program }.into());
    }
}

/// Mai puțin de jumătate din film. Variantele tăiate sau lungite nu diferă atât.
pub fn too_short(real_s: f64, minutes: u32) -> bool {
    minutes >= FEATURE && real_s * 2. < f64::from(minutes) * 60.
}
