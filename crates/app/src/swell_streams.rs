//! Variantele de redare ca parte din `Swell`: după metadate (care spun id-ul IMDb
//! și episoadele), întrebăm add-on-urile pornite care dau stream-uri pentru acel
//! tip și id. Fiecare add-on răspunde pe runtime-ul din `web.rs`; un add-on care
//! nu răspunde nu le oprește pe celelalte.

use futures::channel::oneshot;
use gpui::Context;

use crate::swell::Swell;
use crate::versions::Version;
use crate::versions_ask::{ask_all, stream_target};

impl Swell {
    pub fn fetch_streams(&mut self, cx: &mut Context<Self>) {
        let addons = self.active_addons();
        let Some(state) = &mut self.details else {
            return;
        };
        let Some((kind, id)) = stream_target(&state.details, state.episode) else {
            return;
        };
        let mut askers = Vec::new();
        for addon in addons {
            if addon.manifest.serves("stream", &kind, &id) {
                askers.push(addon);
            }
        }
        let versions = &mut state.versions;
        versions.asked_for = id.clone();
        versions.asked = askers.len();
        versions.loading = !askers.is_empty();
        versions.list.clear();
        let Some(web) = &self.web else {
            return;
        };
        if askers.is_empty() {
            return;
        }
        let (answer, receiver) = oneshot::channel();
        let (http, asked) = (web.http.clone(), id.clone());
        web.runtime.spawn(async move {
            let _ = answer.send(ask_all(http, askers, kind, asked).await);
        });
        cx.spawn(async move |swell, cx| {
            let Ok(list) = receiver.await else {
                return;
            };
            let _ = swell.update(cx, |swell, cx| swell.streams_ready(id, list, cx));
        })
        .detach();
    }

    fn streams_ready(&mut self, id: String, list: Vec<Version>, cx: &mut Context<Self>) {
        let Some(state) = &mut self.details else {
            return;
        };
        if state.versions.asked_for != id {
            return;
        }
        eprintln!("swell: {} variante din add-on-uri pentru {id}", list.len());
        state.versions.list = list;
        state.versions.loading = false;
        cx.notify();
    }
}
