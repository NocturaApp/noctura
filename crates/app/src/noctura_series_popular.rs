//! Serialele populare pe ecranul Seriale, ca parte din `Noctura`: prima pagină la
//! intrarea pe ecran (și din nou după o schimbare în surse, `forget_movies`),
//! următoarele când omul derulează aproape de capăt (`load_more.rs`). Totul pe
//! runtime-ul din `web.rs`; până răspund cataloagele, ecranul arată ce avea.

use futures::channel::oneshot;
use gpui::Context;

use crate::noctura::Noctura;
use crate::series_addons::browse_series;

impl Noctura {
    pub fn load_popular_series(&mut self, cx: &mut Context<Self>) {
        if self.web.is_none() || self.series.asked {
            return;
        }
        self.series.asked = true;
        self.series_page(0, cx);
    }

    pub fn more_series(&mut self, cx: &mut Context<Self>) {
        if !self.series.paging.ready() {
            return;
        }
        self.series.paging.busy = true;
        self.series_page(self.series.paging.skip, cx);
    }

    fn series_page(&mut self, skip: usize, cx: &mut Context<Self>) {
        let Some(web) = &self.web else {
            return;
        };
        let (answer, receiver) = oneshot::channel();
        let (http, addons) = (web.http.clone(), self.browse_list());
        web.runtime.spawn(async move {
            let _ = answer.send(browse_series(http, addons, skip).await);
        });
        cx.spawn(async move |noctura, cx| {
            let page = receiver.await.ok().flatten();
            let _ = noctura.update(cx, |noctura, cx| noctura.series_arrived(skip, page, cx));
        })
        .detach();
    }
}
