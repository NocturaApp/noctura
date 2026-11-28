//! De unde vine filmul pornit de „Redă”: torrentul titlului de la Internet Archive,
//! citit de mpv prin serverul local, sau un link direct dacă motorul n-a pornit
//! (doar în modul direct: cu VPN sau proxy, playerul spune că protecția lipsește).
//! Torrentul are nevoie de câteva secunde (lista de fișiere, primii peers), așa că
//! îl așteptăm pe un task, fără să blocăm fereastra; până atunci playerul arată
//! imaginea titlului, ca la orice film care încă se încarcă.

use std::time::Duration;

use gpui::{Context, Window};
use swell_torrent::{NoSpace, Opened, Pick, Route, Stats, Unprotected};

use crate::archive::torrent_url;
use crate::archive_picks::{archive_item, item};
use crate::net_state::UNPROTECTED_NOTICE;
use crate::player_video::direct_url;
use crate::swell::Swell;

impl Swell {
    /// Încarcă filmul titlului în playerul tocmai deschis: torrentul lui de pe
    /// Internet Archive, același pentru orice titlu (din căutare, rânduri, istoric).
    pub fn load_movie(&mut self, cx: &mut Context<Self>) {
        // Variantele de la add-on-uri au drumul lor (`swell_movie_addon.rs`).
        if self.load_addon_movie(cx) {
            return;
        }
        let Some(player) = &self.player else {
            return;
        };
        let Some(video) = &player.video else {
            return;
        };
        let Some(engine) = &self.torrents else {
            // Cu VPN sau proxy ales, un link direct ar arăta adresa reală: nu-l folosim.
            if self.network.route != Route::Direct {
                self.movie_failed(Unprotected.into());
                return;
            }
            // Linkurile directe nu intră în istoric: sunt doar o rezervă de test, iar
            // mai multe titluri împart același trailer, deci poziția ar fi a nimănui.
            video.load(direct_url(&player.item.name), 0.);
            return;
        };
        let link = torrent_url(&player.item.id);
        eprintln!("swell: pornesc torrentul {link}");
        let file = player.item.file.as_ref().map(|file| file.to_string());
        let answer = engine.open(&link, Pick::Largest(file));
        // Dacă între timp s-a ieșit din player, `visit` s-a schimbat și răspunsul se aruncă.
        let visit = self.visit;
        cx.spawn(async move |swell, cx| {
            let opened = match answer.await {
                Ok(opened) => opened,
                Err(_) => Err(anyhow::anyhow!("motorul de torrent s-a oprit")),
            };
            let _ = swell.update(cx, |swell, cx| swell.movie_ready(visit, &link, opened, cx));
        })
        .detach();
    }

    /// `SWELL_PLAY=Sintel` pornește titlul chiar la deschidere, ca redarea să poată fi
    /// verificată fără click-uri (ca `SWELL_WINDOW` pentru mărimea ferestrei). Numele
    /// sau identificatorul se caută întâi printre titlurile alese (`archive_picks.rs`),
    /// ca să meargă și cele care nu stau în niciun rând, apoi în „Continuă vizionarea”.
    pub fn play_from_env(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wanted = std::env::var("SWELL_PLAY").unwrap_or_default();
        let found = match archive_item(&wanted) {
            Some(known) => Some(item(known.id, known.name)),
            None => self.started_item(&wanted),
        };
        if let Some(item) = found {
            self.play(item, window, cx);
            self.leave_after_env(window, cx);
        }
    }

    /// `SWELL_PLAY_SECONDS=20`, lângă `SWELL_PLAY`, iese din player după 20 de
    /// secunde, ca pauza torrentului și curățenia de după film să poată fi
    /// verificate în jurnal fără click-uri. Doar pentru dezvoltare.
    pub fn leave_after_env(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wanted = std::env::var("SWELL_PLAY_SECONDS").unwrap_or_default();
        let Ok(seconds) = wanted.parse::<u64>() else {
            return;
        };
        cx.spawn_in(window, async move |swell, cx| {
            cx.background_executor()
                .timer(Duration::from_secs(seconds))
                .await;
            let _ = swell.update_in(cx, |swell, window, cx| {
                eprintln!("swell: SWELL_PLAY_SECONDS, ies din player");
                swell.leave_player(window, cx);
            });
        })
        .detach();
    }

    /// Cifrele torrentului din player, pentru panoul „Detalii stream”.
    pub fn torrent_stats(&self) -> Option<Stats> {
        let engine = self.torrents.as_ref()?;
        let opened = self.player.as_ref()?.torrent.as_ref()?;
        engine.stats(&opened.info_hash, opened.file_index)
    }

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
        match opened {
            Ok(opened) => {
                self.start_movie(link, opened);
                self.keep_saving(cx);
            }
            Err(error) => self.movie_failed(error),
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
            "swell: nu pot porni torrentul pentru {}: {error:#}",
            player.item.name
        );
        player.video = None;
        // Un proxy care nu răspunde dă o eroare de conexiune obișnuită; tot protecția e de vină.
        let unprotected = Unprotected::is(&error) || self.unprotected();
        let notice = match (NoSpace::is(&error), unprotected) {
            (true, _) => {
                "Nu mai e loc pe disc pentru acest film. Fă loc (cel puțin 1 GB liber) și încearcă din nou."
            }
            (false, true) => UNPROTECTED_NOTICE,
            (false, false) => "Filmul nu a putut porni. Încearcă din nou puțin mai târziu.",
        };
        if let Some(player) = &mut self.player {
            player.notice = Some(notice);
        }
    }
}
