//! Pagina următoare de filme din cataloagele add-on-urilor, cerută când omul
//! ajunge cu derularea aproape de capătul grilei (`load_more.rs`).

use futures::channel::oneshot;
use gpui::Context;

use crate::movies_addons::browse_addons;
use crate::movies_disk::AddonMovie;
use crate::movies_list::addon_card;
use crate::noctura::Noctura;

impl Noctura {
    pub fn more_movies(&mut self, cx: &mut Context<Self>) {
        let Some(web) = &self.web else {
            return;
        };
        if !self.movies.paging.ready() {
            return;
        }
        self.movies.paging.busy = true;
        let (answer, receiver) = oneshot::channel();
        let (http, addons) = (web.http.clone(), self.browse_list());
        let (defs, skip) = (self.movies.genres.clone(), self.movies.paging.skip);
        web.runtime.spawn(async move {
            let _ = answer.send(browse_addons(http, addons, defs, skip).await);
        });
        cx.spawn(async move |noctura, cx| {
            let page = receiver.await.ok().flatten();
            let _ = noctura.update(cx, |noctura, cx| noctura.movies_page(page, cx));
        })
        .detach();
    }

    /// Fără răspuns ne oprim: altfel semnul de la capăt ar cere la nesfârșit.
    fn movies_page(&mut self, page: Option<(Vec<AddonMovie>, usize)>, cx: &mut Context<Self>) {
        let Some((movies, step)) = page else {
            self.movies.paging.advance(0, 0);
            return;
        };
        let mut fresh = Vec::new();
        for movie in movies {
            let first = self
                .movies
                .found
                .addons
                .iter()
                .any(|seen| seen.id == movie.id);
            let later = self.movies.more.iter().any(|seen| seen.id == movie.id);
            if !first && !later {
                fresh.push(addon_card(&movie));
                self.movies.more.push(movie);
            }
        }
        eprintln!("noctura: încă {} filme din add-on-uri", fresh.len());
        self.movies.paging.advance(step, fresh.len());
        self.fetch_card_thumbs(&fresh, cx);
        cx.notify();
    }
}
