//! Subtitrările filmului pornit, ca parte din `Noctura`: ce titlu cerem (id-ul de la
//! add-on sau id-ul IMDb găsit de Cinemeta pentru un titlu archive.org, episodul la
//! un serial) și cererea către add-on-urile pornite care știu `subtitles`: cel care
//! vine cu Noctura (`opensubtitles.rs`) și cele instalate. Cu toate oprite nu se cere
//! nimic, deci nimic nu iese pe internet.

use futures::channel::oneshot;
use gpui::Context;

use crate::catalog::{Item, Origin};
use crate::lang::{Lang, current};
use crate::noctura::Noctura;
use crate::noctura_subs_wait::attach_when_ready;
use crate::subs_fetch::{Fetched, fetch_all};
use crate::subs_pick::wanted_key;
use crate::versions_ask::stream_target;

impl Noctura {
    /// Tipul și id-ul de cerut. Se află înainte de intrarea în player, cât fereastra
    /// de detalii (cu episodul ales și potrivirea Cinemeta) e încă deschisă.
    pub fn subtitle_target(&self, item: &Item) -> Option<(String, String)> {
        if let Some(state) = &self.details
            && state.details.item.id == item.id
        {
            return stream_target(&state.details, state.episode);
        }
        // Un episod pornit din „Continuă” sau din ecranul Seriale își știe id-ul.
        if let Some(episode) = &item.episode
            && !episode.stremio_id.is_empty()
        {
            return Some(("series".to_string(), episode.stremio_id.clone()));
        }
        match &item.origin {
            Origin::Addon { kind } => Some((kind.to_string(), item.id.to_string())),
            Origin::Archive => None,
        }
    }

    /// Întreabă add-on-urile, apoi pune în player ce au adus, odată cu pistele din
    /// film. Și fără nimic de întrebat (titlu fără id IMDb, add-on-uri oprite),
    /// pistele din film tot ajung în meniu.
    pub fn fetch_subtitles(&mut self, target: Option<(String, String)>, cx: &mut Context<Self>) {
        let lang = current();
        let wanted = wanted_key(&self.prefs.subs_lang, lang);
        if let Some(player) = &mut self.player {
            player.subs.wanted = wanted.clone();
        }
        let receiver = self.ask_addons(target, wanted, lang);
        // Ca la film: dacă s-a ieșit din player între timp, `visit` s-a schimbat.
        let visit = self.visit;
        cx.spawn(async move |noctura, cx| {
            if let Some(receiver) = receiver
                && let Ok(fetched) = receiver.await
            {
                let _ = noctura.update(cx, |noctura, _| {
                    if let Some(player) = &mut noctura.player
                        && noctura.visit == visit
                    {
                        player.subs.waiting = fetched.files;
                        player.subs.more = fetched.later;
                    }
                });
            }
            attach_when_ready(&noctura, visit, cx).await;
        })
        .detach();
    }

    /// `None` când n-are cine să fie întrebat.
    fn ask_addons(
        &self,
        target: Option<(String, String)>,
        wanted: String,
        lang: Lang,
    ) -> Option<oneshot::Receiver<Fetched>> {
        let (kind, id) = target?;
        let mut askers = Vec::new();
        for addon in self.subtitle_addons() {
            if addon.manifest.serves("subtitles", &kind, &id) {
                askers.push(addon);
            }
        }
        let web = self.web.as_ref()?;
        if askers.is_empty() {
            return None;
        }
        eprintln!("noctura: cer subtitrări pentru {kind} {id}");
        let (answer, receiver) = oneshot::channel();
        let http = web.http.clone();
        web.runtime.spawn(async move {
            let _ = answer.send(fetch_all(http, askers, kind, id, wanted, lang).await);
        });
        Some(receiver)
    }
}
