//! Subtitrările unui titlu de pe archive.org pornit fără fereastra de detalii
//! (din „Continuă” sau „Urmează”). Id-ul IMDb, după care se cer subtitrările, îl
//! știu doar metadatele cu potrivirea Cinemeta; fără pasul ăsta filmul n-avea
//! niciodată subtitrări. Metadatele sunt de obicei deja pe disc, deci vin repede.

use futures::channel::oneshot;
use gpui::Context;

use crate::catalog::{Item, Origin};
use crate::episode_ref::EpisodeRef;
use crate::noctura::Noctura;
use crate::series_next::is_current;
use crate::title_meta::Meta;
use crate::web_meta::{Ask, load_meta};

impl Noctura {
    pub fn fetch_subtitles_from_meta(&mut self, item: &Item, cx: &mut Context<Self>) {
        let (Origin::Archive, Some(web)) = (&item.origin, &self.web) else {
            return;
        };
        let ask = Ask {
            id: item.id.to_string(),
            hint: item.file.as_ref().map(|file| file.to_string()),
            name: item.name.to_string(),
            cinemeta: self.cinemeta_on(),
        };
        let (answer, receiver) = oneshot::channel();
        let http = web.http.clone();
        web.runtime.spawn(async move {
            let _ = answer.send(load_meta(http, ask).await);
        });
        let (visit, episode) = (self.visit, item.episode.clone());
        cx.spawn(async move |noctura, cx| {
            let Ok(Ok(meta)) = receiver.await else {
                return;
            };
            let target = target_in(&meta, episode.as_ref());
            let _ = noctura.update(cx, |noctura, cx| {
                // Între timp s-a ieșit din player sau s-a pornit alt titlu.
                if noctura.visit == visit && noctura.player.is_some() {
                    noctura.fetch_subtitles(target, cx);
                }
            });
        })
        .detach();
    }
}

/// Filmul își are id-ul în metadate; un capitol îl are doar dacă Cinemeta îl știe.
fn target_in(meta: &Meta, episode: Option<&EpisodeRef>) -> Option<(String, String)> {
    let kind = meta.stremio_kind.clone()?;
    let Some(episode) = episode else {
        return Some((kind, meta.stremio_id.clone()?));
    };
    for known in &meta.episodes {
        if is_current(episode, known) && !known.id.is_empty() {
            return Some((kind, known.id.clone()));
        }
    }
    None
}
