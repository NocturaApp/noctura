//! Serialele populare pe ecranul Seriale, ca parte din `Swell`: se cer la prima
//! intrare pe ecran, pe runtime-ul din `web.rs`, și din nou după o schimbare în
//! surse (`forget_movies`). Până răspund cataloagele, ecranul arată ce avea.

use futures::channel::oneshot;
use gpui::Context;

use crate::series_addons::browse_series;
use crate::swell::Swell;

impl Swell {
    pub fn load_popular_series(&mut self, cx: &mut Context<Self>) {
        let Some(web) = &self.web else {
            return;
        };
        if self.series.asked {
            return;
        }
        self.series.asked = true;
        let (answer, receiver) = oneshot::channel();
        let (http, addons) = (web.http.clone(), self.browse_list());
        web.runtime.spawn(async move {
            let _ = answer.send(browse_series(http, addons).await);
        });
        cx.spawn(async move |swell, cx| {
            let Ok(cards) = receiver.await else {
                return;
            };
            let _ = swell.update(cx, |swell, cx| {
                eprintln!("swell: seriale din add-on-uri: {}", cards.len());
                swell.fetch_card_thumbs(&cards, cx);
                swell.series.popular = cards;
                cx.notify();
            });
        })
        .detach();
    }
}
