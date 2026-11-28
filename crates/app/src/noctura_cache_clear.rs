//! Golirea cache-ului ca parte din `Noctura`: motorul șterge pe firul lui
//! (`Engine::clear`), iar când termină recitim cât ocupă, ca fila „Stocare” să
//! arate cifrele noi.

use gpui::Context;

use crate::noctura::Noctura;

impl Noctura {
    pub fn clear_cache_now(&mut self, cx: &mut Context<Self>) {
        let Some(engine) = &self.torrents else {
            return;
        };
        eprintln!("noctura: golesc cache-ul, la cererea din Setări");
        let done = engine.clear();
        cx.spawn(async move |noctura, cx| {
            let _ = done.await;
            let _ = noctura.update(cx, |noctura, cx| noctura.refresh_usage(cx));
        })
        .detach();
    }
}
