//! Istoricul de vizionare ca parte din `Swell`: filmul pornește de unde ai rămas,
//! poziția se salvează la ~10 secunde și la ieșirea din player sau din aplicație,
//! iar Acasă se reface din istoric după fiecare film (`swell_home.rs`).
//!
//! Toate citirile și scrierile se fac pe firul ferestrei: fiecare atinge un singur
//! rând dintr-o bază de date locală în modul WAL (vezi `swell-library`), deci
//! durează sub o milisecundă, mult sub un cadru. Un fir separat ar complica totul
//! fără să se vadă vreo diferență.

use std::time::Duration;

use gpui::Context;
use swell_torrent::Opened;

use crate::catalog::Watched;
use crate::history::{remember, start_at, watched};
use crate::swell::Swell;

/// Cât de des se salvează poziția în timpul redării (PLAN.md, secțiunea 8).
const SAVE_EVERY: Duration = Duration::from_secs(10);

impl Swell {
    /// Unde ai rămas într-un titlu, pentru fereastra de detalii.
    pub fn watched(&self, id: &str) -> Option<Watched> {
        watched(self.library.as_ref()?, id)
    }

    /// Torrentul e gata: filmul intră în istoric și pornește de unde ai rămas.
    /// mpv sare la `start` înainte de primul cadru, deci începutul nu se vede deloc.
    pub fn start_movie(&mut self, link: &str, opened: Opened) {
        let Some(player) = &mut self.player else {
            return;
        };
        let mut start = 0.;
        // Istoricul reia titlurile prin torrentul lor de pe archive.org. Dintr-un
        // add-on intră doar episoadele: magnetul și fișierul lor le pornesc din nou.
        let remembered = player.item.stream.is_none() || player.item.episode.is_some();
        if let Some(library) = &self.library
            && remembered
        {
            player.file_id = remember(library, &player.item, link, &opened);
            if let Some(file_id) = player.file_id {
                start = start_at(library, file_id);
            }
        }
        // În terminal se vede de unde s-a reluat, ca reluarea să poată fi verificată.
        eprintln!("swell: {} pornește de la {start:.0} s", player.item.name);
        if let Some(video) = &player.video {
            video.load(&opened.url, start);
        }
        let (hash, item) = (opened.info_hash.clone(), player.item.clone());
        player.torrent = Some(opened);
        self.remember_torrent(&hash, &item);
        // Episoadele n-au genuri pe ecranul Filme, deci n-ar schimba recomandările.
        if item.episode.is_none() {
            self.remember_taste(&item.id);
        }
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

    /// La Cmd+Q și la închiderea ferestrei, poziția și setările se salvează o ultimă dată.
    pub fn save_on_quit(cx: &mut Context<Self>) {
        cx.on_app_quit(|swell, _| {
            swell.save_progress();
            swell.prefs.save_if_changed();
            async {}
        })
        .detach();
        cx.on_release(|swell, _| {
            swell.save_progress();
            swell.prefs.save_if_changed();
        })
        .detach();
    }
}
