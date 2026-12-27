//! Categoriile de la Cinemeta ca parte din `Noctura`: la pornire, după filmele de pe
//! disc, și la fiecare clic pe Acasă, Filme sau Seriale (`noctura_tabs.rs`) cerem
//! alt set (`discover_plan.rs`). Cele aduse se adună, ca la fiecare reîmprospătare
//! să fie de unde alege; cele mai vechi pleacă după `KEPT`.

use futures::channel::oneshot;
use gpui::Context;

use crate::cinemeta::NAME;
use crate::discover_fetch::{FoundRow, discover};
use crate::discover_plan::plan;
use crate::kids_plan::{kids_genre, kids_plan};
use crate::movies_list::movie_cards;
use crate::noctura::Noctura;
use crate::series_list::series_cards;
use crate::taste::now_secs;

const KEPT: usize = 40;
/// Pozele grilelor Filme și Seriale: doar primele, restul vin la derulare.
const GRID_THUMBS: usize = 120;

impl Noctura {
    pub fn discover(&mut self, cx: &mut Context<Self>) {
        // Cinemeta dă titlurile, dar fără un add-on de stream-uri n-ar avea de unde
        // porni; e aceeași regulă ca pe ecranul Filme (`browse_list`).
        let streams = self
            .browse_list()
            .iter()
            .any(|addon| addon.manifest.name == NAME);
        if !streams {
            return;
        }
        // Separat și pe fundal: Acasă nu așteaptă filmele actorilor, studiourilor și sărbătorii.
        self.fetch_actor_films(cx);
        self.fetch_studios(cx);
        self.fetch_season(cx);
        let Some(web) = &self.web else {
            return;
        };
        if self.movies.discovering {
            return;
        }
        self.movies.discovering = true;
        // Profilul „Copii” are categoriile lui (`kids_plan.rs`).
        let asks = match self.kids() {
            true => kids_plan(),
            false => plan(&self.taste_profile(), self.home_seed, this_year()),
        };
        let (answer, receiver) = oneshot::channel();
        let http = web.http.clone();
        web.runtime.spawn(async move {
            let _ = answer.send(discover(http, asks).await);
        });
        cx.spawn(async move |noctura, cx| {
            let rows = receiver.await.unwrap_or_default();
            let _ = noctura.update(cx, |noctura, cx| noctura.discovered(rows, cx));
        })
        .detach();
    }

    fn discovered(&mut self, rows: Vec<FoundRow>, cx: &mut Context<Self>) {
        self.movies.discovering = false;
        eprintln!("noctura: {} categorii noi de la Cinemeta", rows.len());
        for row in rows {
            if self.kids() && !kids_genre(&row.ask.genre) {
                continue;
            }
            let title = row.ask.title.ro.clone();
            self.movies
                .discover
                .retain(|known| known.ask.title.ro != title);
            self.movies.discover.push(row);
        }
        let extra = self.movies.discover.len().saturating_sub(KEPT);
        self.movies.discover.drain(..extra);
        self.refresh_shelves();
        // În terminal se vede ce rânduri a ales motorul și în ce ordine.
        let names: Vec<&str> = self
            .shelves
            .iter()
            .map(|shelf| shelf.name.as_ref())
            .collect();
        eprintln!("noctura: Acasă: {}", names.join(" · "));
        self.fetch_shelf_thumbs(cx);
        let mut grids = movie_cards(&self.movies);
        grids.truncate(GRID_THUMBS);
        grids.extend(series_cards(self).into_iter().take(GRID_THUMBS));
        self.fetch_card_thumbs(&grids, cx);
        self.pick_featured(cx);
        self.fetch_setup_thumbs(cx);
        cx.notify();
    }
}

/// Anul de acum, pentru „Noutăți”; un an are în medie 365,2425 zile.
fn this_year() -> u32 {
    1970 + (now_secs() / 31_556_952) as u32
}
