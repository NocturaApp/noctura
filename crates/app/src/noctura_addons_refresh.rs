//! Un add-on din listă fără manifest pe disc (adăugat înainte ca Noctura să-l
//! verifice, sau cu folderul `addons/` șters) se verifică din nou la pornire, în
//! fundal: dacă răspunde, rândul lui primește numele și descrierea adevărate.

use futures::channel::oneshot;
use gpui::Context;
use noctura_addons::{Addon, install};

use crate::addons_disk::{load_addon, save_addon};
use crate::noctura::Noctura;
use crate::settings_source_add::push_addon;

impl Noctura {
    pub fn refresh_missing_addons(&self, cx: &mut Context<Self>) {
        let Some(web) = &self.web else {
            return;
        };
        for source in &self.prefs.sources {
            if source.kind != "ADD-ON STREMIO" || source.link.is_empty() {
                continue;
            }
            if load_addon(source.link).is_some() {
                continue;
            }
            let (answer, receiver) = oneshot::channel();
            let (http, link) = (web.http.clone(), source.link.to_string());
            web.runtime.spawn(async move {
                let _ = answer.send(install(&http, &link).await);
            });
            let old = source.link;
            cx.spawn(async move |noctura, cx| {
                if let Ok(Ok(addon)) = receiver.await {
                    let _ =
                        noctura.update(cx, |noctura, cx| noctura.addon_refreshed(old, addon, cx));
                }
            })
            .detach();
        }
    }

    /// Rândul vechi iese, iar în locul lui intră cel cu numele din manifest.
    fn addon_refreshed(&mut self, old: &str, addon: Addon, cx: &mut Context<Self>) {
        save_addon(&addon);
        let sources = &mut self.prefs.sources;
        let Some(index) = sources.iter().position(|source| source.link == old) else {
            return;
        };
        let enabled = sources[index].enabled;
        sources.remove(index);
        push_addon(sources, &addon);
        // Rândul nou e la capăt; îl punem înapoi unde era, cu aceeași alegere.
        if let Some(mut row) = sources.pop() {
            row.enabled = enabled;
            sources.insert(index, row);
        }
        self.addons.retain(|known| known.link != addon.link);
        self.addons.push(addon);
        cx.notify();
    }
}
