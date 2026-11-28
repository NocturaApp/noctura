//! De unde vine filmul pornit de „Redă”: torrentul titlului de la Internet Archive,
//! citit de mpv prin serverul local, sau un link direct pentru titlurile fără
//! torrent. Torrentul are nevoie de câteva secunde (lista de fișiere, primii peers),
//! așa că îl așteptăm pe un task, fără să blocăm fereastra; până atunci playerul
//! arată imaginea titlului, ca la orice film care încă se încarcă.

use gpui::{Context, Window};
use swell_torrent::{Opened, Stats};

use crate::demo_torrents::{archive_item, torrent_url};
use crate::player_video::direct_url;
use crate::swell::Swell;

impl Swell {
    /// Încarcă filmul titlului în playerul tocmai deschis.
    pub fn load_movie(&mut self, title: &'static str, cx: &mut Context<Self>) {
        let Some(video) = self
            .player
            .as_ref()
            .and_then(|player| player.video.as_ref())
        else {
            return;
        };
        let (Some(engine), Some(item)) = (&self.torrents, archive_item(title)) else {
            video.load(direct_url(title));
            return;
        };
        let answer = engine.open(&torrent_url(item.id), item.file);
        // Dacă între timp s-a ieșit din player, `visit` s-a schimbat și răspunsul se aruncă.
        let visit = self.visit;
        cx.spawn(async move |swell, cx| {
            let opened = match answer.await {
                Ok(opened) => opened,
                Err(_) => Err(anyhow::anyhow!("motorul de torrent s-a oprit")),
            };
            let _ = swell.update(cx, |swell, cx| swell.movie_ready(visit, opened, cx));
        })
        .detach();
    }

    /// `SWELL_PLAY=Sintel` pornește titlul chiar la deschidere, ca redarea să poată fi
    /// verificată fără click-uri (ca `SWELL_WINDOW` pentru mărimea ferestrei).
    pub fn play_from_env(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wanted = std::env::var("SWELL_PLAY").unwrap_or_default();
        let mut found = None;
        for shelf in &self.shelves {
            for card in &shelf.cards {
                if card.name == wanted {
                    found = Some((card.name, card.art));
                }
            }
        }
        if let Some((title, art)) = found {
            self.play(title, art, window, cx);
        }
    }

    /// Cifrele torrentului din player, pentru panoul „Detalii stream”.
    pub fn torrent_stats(&self) -> Option<Stats> {
        let engine = self.torrents.as_ref()?;
        let opened = self.player.as_ref()?.torrent.as_ref()?;
        engine.stats(&opened.info_hash, opened.file_index)
    }

    fn movie_ready(
        &mut self,
        visit: usize,
        opened: anyhow::Result<Opened>,
        cx: &mut Context<Self>,
    ) {
        let Some(player) = &mut self.player else {
            return;
        };
        if self.visit != visit {
            return;
        }
        match opened {
            Ok(opened) => {
                if let Some(video) = &player.video {
                    video.load(&opened.url);
                }
                player.torrent = Some(opened);
            }
            Err(error) => {
                // Fără film rămâne imaginea titlului, ca atunci când mpv nu poate deschide ceva.
                eprintln!(
                    "swell: nu pot porni torrentul pentru {}: {error:#}",
                    player.title
                );
                player.video = None;
            }
        }
        cx.notify();
    }
}
