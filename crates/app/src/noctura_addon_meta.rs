//! Detaliile unui titlu găsit într-un add-on: de la primul add-on pornit care le
//! știe pentru tipul și id-ul lui, altfel de la Cinemeta. Se țin pe disc ca toate
//! metadatele (`stremio_cache.rs`) și ajung în fereastră prin `meta_ready`.

use futures::channel::oneshot;
use gpui::Context;
use noctura_addons::Addon;

use crate::catalog::Item;
use crate::noctura::Noctura;
use crate::stremio_cache::load_stremio;
use crate::stremio_meta::meta_of;

impl Noctura {
    pub fn fetch_addon_meta(&mut self, item: &Item, kind: &str, cx: &mut Context<Self>) {
        let id = item.id.to_string();
        let (Some(web), Some(addon)) = (&self.web, self.meta_source(kind, &id)) else {
            self.meta_ready(id, None, cx);
            return;
        };
        let (answer, receiver) = oneshot::channel();
        let (http, kind, asked) = (web.http.clone(), kind.to_string(), id.clone());
        web.runtime.spawn(async move {
            let found = load_stremio(&http, &addon, &kind, &asked).await;
            let meta = found.map(|found| meta_of(&found, &addon.manifest.name));
            let _ = answer.send(meta);
        });
        cx.spawn(async move |noctura, cx| {
            let meta = match receiver.await {
                Ok(Ok(meta)) => Some(meta),
                Ok(Err(error)) => {
                    eprintln!("noctura: nu pot aduce detaliile pentru {id}: {error:#}");
                    None
                }
                Err(_) => None,
            };
            let _ = noctura.update(cx, |noctura, cx| noctura.meta_ready(id, meta, cx));
        })
        .detach();
    }

    /// Cine știe detaliile: un add-on pornit cu resursa `meta`, apoi Cinemeta.
    fn meta_source(&self, kind: &str, id: &str) -> Option<Addon> {
        for addon in self.active_addons() {
            if addon.manifest.serves("meta", kind, id) {
                return Some(addon);
            }
        }
        let cinemeta = self.cinemeta_addon()?;
        match cinemeta.manifest.serves("meta", kind, id) {
            true => Some(cinemeta),
            false => None,
        }
    }
}
