//! Istoricul de vizionare ca parte din `Swell`: filmul pornește de unde ai rămas,
//! poziția se salvează la ~10 secunde și la ieșirea din player sau din aplicație,
//! iar Acasă se reface din istoric după fiecare film.
//!
//! Toate citirile și scrierile se fac pe firul ferestrei: fiecare atinge un singur
//! rând dintr-o bază de date locală în modul WAL (vezi `swell-library`), deci
//! durează sub o milisecundă, mult sub un cadru. Un fir separat ar complica totul
//! fără să se vadă vreo diferență.

use std::time::Duration;

use gpui::Context;
use swell_torrent::Opened;

use crate::catalog::Watched;
use crate::demo;
use crate::history::{continue_shelf, remember, start_at, watched};
use crate::swell::Swell;

/// Cât de des se salvează poziția în timpul redării (PLAN.md, secțiunea 8).
const SAVE_EVERY: Duration = Duration::from_secs(10);

impl Swell {
    /// Rândul „Continuă vizionarea” și bara „Ai rămas la …” de pe Acasă, din istoric.
    pub fn refresh_history(&mut self) {
        let mut shelves = Vec::new();
        let mut featured = demo::featured();
        if let Some(library) = &self.library {
            if let Some(shelf) = continue_shelf(library) {
                shelves.push(shelf);
            }
            featured.watched = watched(library, featured.name);
        }
        shelves.extend(demo::shelves());
        self.shelves = shelves;
        self.featured = featured;
    }

    /// Unde ai rămas într-un titlu, pentru fereastra de detalii.
    pub fn watched(&self, name: &str) -> Option<Watched> {
        watched(self.library.as_ref()?, name)
    }

    /// Torrentul e gata: filmul intră în istoric și pornește de unde ai rămas.
    /// mpv sare la `start` înainte de primul cadru, deci începutul nu se vede deloc.
    pub fn start_movie(&mut self, link: &str, opened: Opened) {
        let Some(player) = &mut self.player else {
            return;
        };
        let mut start = 0.;
        if let Some(library) = &self.library {
            player.file_id = remember(library, player.title, player.art, link, &opened);
            if let Some(file_id) = player.file_id {
                start = start_at(library, file_id);
            }
        }
        // În terminal se vede de unde s-a reluat, ca reluarea să poată fi verificată.
        eprintln!("swell: {} pornește de la {start:.0} s", player.title);
        if let Some(video) = &player.video {
            video.load(&opened.url, start);
        }
        player.torrent = Some(opened);
    }

    /// Scrie unde a ajuns filmul deschis, dacă e în istoric.
    pub fn save_progress(&self) {
        let (Some(library), Some(player)) = (&self.library, &self.player) else {
            return;
        };
        let Some(file_id) = player.file_id else {
            return;
        };
        // Cât timp mpv încă citește începutul, durata e 0 și poziția nu înseamnă
        // nimic; n-o scriem peste cea bună de data trecută.
        let duration = player.duration();
        if duration <= 0. {
            return;
        }
        if let Err(error) = library.save_position(file_id, player.position(), duration) {
            eprintln!("swell: nu pot salva poziția: {error:#}");
        }
    }

    /// Salvează poziția la fiecare `SAVE_EVERY`, până la ieșirea din player
    /// (atunci `visit` se schimbă și bucla se oprește).
    pub fn keep_saving(&self, cx: &mut Context<Self>) {
        let visit = self.visit;
        cx.spawn(async move |swell, cx| {
            loop {
                cx.background_executor().timer(SAVE_EVERY).await;
                let open = swell.update(cx, |swell, _| {
                    if swell.visit == visit {
                        swell.save_progress();
                    }
                    swell.visit == visit
                });
                match open {
                    Ok(true) => {}
                    _ => return,
                }
            }
        })
        .detach();
    }

    /// La Cmd+Q și la închiderea ferestrei, poziția se salvează o ultimă dată.
    pub fn save_on_quit(cx: &mut Context<Self>) {
        cx.on_app_quit(|swell, _| {
            swell.save_progress();
            async {}
        })
        .detach();
        cx.on_release(|swell, _| swell.save_progress()).detach();
    }
}
