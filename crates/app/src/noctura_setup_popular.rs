//! Filmele populare de la pasul „Ce-ți place?”, când încă nu e niciun gen bifat.
//! Catalogul obișnuit (`noctura_discover.rs`) se cere doar cu un add-on de stream-uri,
//! ca pe Acasă să nu apară titluri care n-au de unde porni. La configurare însă
//! add-on-ul (Torrentio) vine abia la pasul „Surse”, iar filmele de aici servesc
//! doar la ales gusturi, deci le cerem separat și le ținem doar pentru acest pas.

use futures::channel::oneshot;
use gpui::Context;

use crate::discover_fetch::{FoundRow, discover};
use crate::discover_plan::{Shape, ask};
use crate::home_rows::RowTitle;
use crate::noctura::Noctura;

impl Noctura {
    pub fn fetch_setup_popular(&mut self, cx: &mut Context<Self>) {
        let Some(web) = &self.web else {
            return;
        };
        // Fără gen: lista „top” întreagă de la Cinemeta (`discover_fetch.rs`).
        let title = RowTitle {
            ro: "Populare".to_string(),
            en: "Popular".to_string(),
        };
        let asks = vec![ask("movie", "top", "", title, Shape::Genre)];
        let (answer, receiver) = oneshot::channel();
        let http = web.http.clone();
        web.runtime.spawn(async move {
            let _ = answer.send(discover(http, asks).await);
        });
        cx.spawn(async move |noctura, cx| {
            let rows = receiver.await.unwrap_or_default();
            let _ = noctura.update(cx, |noctura, cx| noctura.setup_popular_found(rows, cx));
        })
        .detach();
    }

    fn setup_popular_found(&mut self, rows: Vec<FoundRow>, cx: &mut Context<Self>) {
        // Intrat de două ori în pas înainte de răspuns: ținem un singur rând.
        let known = self
            .setup
            .genre_rows
            .iter()
            .any(|row| row.ask.genre.is_empty());
        if !known {
            self.setup.genre_rows.extend(rows);
        }
        self.fetch_setup_thumbs(cx);
        cx.notify();
    }
}
