//! Golirea cache-ului ca parte din `Swell`: motorul șterge pe firul lui
//! (`Engine::clear`), iar când termină recitim cât ocupă, ca fila „Stocare” să
//! arate cifrele noi.

use gpui::Context;

use crate::swell::Swell;

impl Swell {
    pub fn clear_cache_now(&mut self, cx: &mut Context<Self>) {
        let Some(engine) = &self.torrents else {
            return;
        };
        eprintln!("swell: golesc cache-ul, la cererea din Setări");
        let done = engine.clear();
        cx.spawn(async move |swell, cx| {
            let _ = done.await;
            let _ = swell.update(cx, |swell, cx| swell.refresh_usage(cx));
        })
        .detach();
    }
}
