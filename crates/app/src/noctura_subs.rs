//! Subtitrările filmului pornit, ca parte din `Noctura`: ce titlu cerem (id-ul de la
//! add-on sau id-ul IMDb găsit de Cinemeta pentru un titlu archive.org, episodul la
//! un serial) și cererea către add-on-urile pornite care știu `subtitles`: cel care
//! vine cu Noctura (`opensubtitles.rs`) și cele instalate. Cu toate oprite nu se cere
//! nimic, deci nimic nu iese pe internet.

use futures::channel::oneshot;
use gpui::Context;
use noctura_addons::Addon;

use crate::catalog::{Item, Origin};
use crate::lang::current;
use crate::noctura::Noctura;
use crate::noctura_subs_wait::attach_when_ready;
use crate::opensubtitles;
use crate::subs_fetch::fetch_all;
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

    pub fn fetch_subtitles(&mut self, target: Option<(String, String)>, cx: &mut Context<Self>) {
        let Some((kind, id)) = target else {
            return;
        };
        let mut askers = Vec::new();
        for addon in self.subtitle_addons() {
            if addon.manifest.serves("subtitles", &kind, &id) {
                askers.push(addon);
            }
        }
        let Some(web) = &self.web else {
            return;
        };
        if askers.is_empty() {
            return;
        }
        eprintln!("noctura: cer subtitrări pentru {kind} {id}");
        let (answer, receiver) = oneshot::channel();
        let (http, lang) = (web.http.clone(), current());
        let wanted = wanted_key(&self.prefs.subs_lang, lang);
        if let Some(player) = &mut self.player {
            player.subs.wanted = wanted.clone();
        }
        web.runtime.spawn(async move {
            let _ = answer.send(fetch_all(http, askers, kind, id, wanted, lang).await);
        });
        // Ca la film: dacă s-a ieșit din player între timp, `visit` s-a schimbat.
        let visit = self.visit;
        cx.spawn(async move |noctura, cx| {
            let Ok(fetched) = receiver.await else {
                return;
            };
            let _ = noctura.update(cx, |noctura, _| {
                if let Some(player) = &mut noctura.player
                    && noctura.visit == visit
                {
                    player.subs.waiting = fetched.files;
                    player.subs.more = fetched.later;
                }
            });
            attach_when_ready(&noctura, visit, cx).await;
        })
        .detach();
    }

    /// Add-on-urile pornite și, dacă rândul lui e pornit, OpenSubtitles al nostru.
    /// Unul instalat deja de mână cu același link nu se întreabă de două ori.
    fn subtitle_addons(&self) -> Vec<Addon> {
        let mut all = self.active_addons();
        let builtin_on = self
            .prefs
            .sources
            .iter()
            .any(|source| source.name == opensubtitles::NAME && source.enabled);
        let installed = all.iter().any(|addon| addon.link == opensubtitles::LINK);
        if builtin_on && !installed {
            all.push(opensubtitles::addon());
        }
        all
    }
}
