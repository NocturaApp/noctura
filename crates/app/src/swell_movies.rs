//! Ecranul Filme ca parte din `Swell`, la prima intrare pe el: întâi titlurile de
//! data trecută (`movies_disk.rs`), ca ecranul să apară plin imediat, apoi căutările
//! din nou (`swell_movies_search.rs`). Totul pe runtime-ul din `web.rs`.

use futures::channel::oneshot;
use gpui::Context;

use crate::movie_genres::GenresFile;
use crate::movies_disk::{MoviesSaved, read_movies};
use crate::movies_list::movie_cards;
use crate::paging::Paging;
use crate::swell::Swell;

impl Swell {
    /// După o schimbare în surse (add-on instalat, pornit, oprit sau șters):
    /// la următoarea intrare pe ecranele Filme și Seriale, cataloagele se cer din nou.
    pub fn forget_movies(&mut self) {
        self.movies.asked = false;
        self.series.asked = false;
        self.movies.paging = Paging::default();
        self.series.paging = Paging::default();
    }

    pub fn load_movies(&mut self, cx: &mut Context<Self>) {
        let Some(web) = &self.web else {
            return;
        };
        if self.movies.asked {
            return;
        }
        self.movies.asked = true;
        let (answer, receiver) = oneshot::channel();
        web.runtime.spawn(async move {
            let _ = answer.send(read_movies());
        });
        cx.spawn(async move |swell, cx| {
            let Ok((genres, saved)) = receiver.await else {
                return;
            };
            let _ = swell.update(cx, |swell, cx| swell.movies_read(genres, saved, cx));
        })
        .detach();
    }

    fn movies_read(
        &mut self,
        genres: anyhow::Result<GenresFile>,
        saved: MoviesSaved,
        cx: &mut Context<Self>,
    ) {
        let file = match genres {
            Ok(file) => file,
            Err(error) => {
                eprintln!("swell: genurile filmelor lipsesc: {error:#}");
                return;
            }
        };
        self.movies.genres = file.genres;
        self.movies.found = saved;
        eprintln!(
            "swell: Filme din cache: {} titluri",
            movie_cards(&self.movies).len()
        );
        // Miniaturile gata pe disc se sar repede; lipsesc doar cele noi.
        self.fetch_card_thumbs(&movie_cards(&self.movies), cx);
        self.refresh_shelves();
        self.pick_featured(cx);
        self.search_movies(file.source, cx);
        self.discover(cx);
        cx.notify();
    }
}
