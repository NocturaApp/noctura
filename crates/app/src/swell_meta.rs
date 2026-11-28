//! Metadatele de la archive.org ca parte din `Swell`: le cerem când se deschide
//! fereastra de detalii și o dată pentru imaginea mare de pe Acasă. Cererea merge
//! pe runtime-ul din `web.rs`; răspunsul ajunge doar la titlul pentru care a fost
//! cerut, dacă între timp s-a deschis altul.

use futures::channel::oneshot;
use gpui::Context;

use crate::archive_meta::Meta;
use crate::catalog::Item;
use crate::swell::Swell;
use crate::web_meta::load_meta;

impl Swell {
    pub fn fetch_meta(&mut self, item: &Item, cx: &mut Context<Self>) {
        let Some(web) = &self.web else {
            // Fără rețea nu vine nimic; detaliile spun asta în loc să se încarce mereu.
            self.meta_ready(item.id.to_string(), None, cx);
            return;
        };
        let (answer, receiver) = oneshot::channel();
        let (http, id) = (web.http.clone(), item.id.to_string());
        let hint = item.file.as_ref().map(|file| file.to_string());
        web.runtime.spawn(async move {
            let _ = answer.send(load_meta(http, id, hint).await);
        });
        let id = item.id.to_string();
        cx.spawn(async move |swell, cx| {
            let meta = match receiver.await {
                Ok(Ok(meta)) => Some(meta),
                Ok(Err(error)) => {
                    eprintln!("swell: nu pot aduce metadatele pentru {id}: {error:#}");
                    None
                }
                Err(_) => None,
            };
            let _ = swell.update(cx, |swell, cx| swell.meta_ready(id, meta, cx));
        })
        .detach();
    }

    fn meta_ready(&mut self, id: String, meta: Option<Meta>, cx: &mut Context<Self>) {
        if let Some(state) = &mut self.details
            && state.details.item.id.as_ref() == id
        {
            state.details.meta = meta.clone();
            state.details.loaded = true;
        }
        if self.featured.item.id.as_ref() == id && meta.is_some() {
            self.featured.meta = meta;
        }
        cx.notify();
    }
}
