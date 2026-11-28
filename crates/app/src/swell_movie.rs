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
            // Linkurile directe nu intră în istoric: sunt doar o rezervă de test, iar
            // mai multe titluri împart același trailer, deci poziția ar fi a nimănui.
            video.load(direct_url(title), 0.);
            return;
        };
        let link = torrent_url(item.id);
        let answer = engine.open(&link, item.file);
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
    /// verificată fără click-uri (ca `SWELL_WINDOW` pentru mărimea ferestrei).
    pub fn play_from_env(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wanted = std::env::var("SWELL_PLAY").unwrap_or_default();
        // Tabelul torentelor demo are toate titlurile care se pot reda, și pe cele
        // care nu stau în niciun rând (Sintel e doar în imaginea mare).
        if let Some(item) = archive_item(&wanted) {
            self.play(item.name, item.art, window, cx);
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
        link: &str,
        opened: anyhow::Result<Opened>,
        cx: &mut Context<Self>,
    ) {
        // Dacă între timp s-a ieșit din player, răspunsul nu mai are unde merge.
        if self.visit != visit || self.player.is_none() {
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

    /// Fără film rămâne imaginea titlului, ca atunci când mpv nu poate deschide ceva.
    fn movie_failed(&mut self, error: anyhow::Error) {
        if let Some(player) = &mut self.player {
            eprintln!(
                "swell: nu pot porni torrentul pentru {}: {error:#}",
                player.title
            );
            player.video = None;
        }
    }
}
