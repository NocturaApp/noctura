//! Filmele de sărbători ca parte din `Noctura`: se cer pe fundal, odată cu
//! categoriile de la Cinemeta (`noctura_discover.rs`), doar cât ține sărbătoarea.

use futures::channel::oneshot;
use gpui::Context;

use crate::noctura::Noctura;
use crate::season_films::{SeasonFilms, fetch_season_films, season_now};

impl Noctura {
    pub fn fetch_season(&mut self, cx: &mut Context<Self>) {
        let (Some(web), Some(season)) = (&self.web, season_now()) else {
            return;
        };
        let known = self.movies.season.as_ref();
        if known.is_some_and(|known| known.season == season) {
            return;
        }
        let (answer, receiver) = oneshot::channel();
        let http = web.http.clone();
        web.runtime.spawn(async move {
            let _ = answer.send(fetch_season_films(http, season).await);
        });
        cx.spawn(async move |noctura, cx| {
            let Ok(found) = receiver.await else {
                return;
            };
            let _ = noctura.update(cx, |noctura, cx| noctura.season_found(found, cx));
        })
        .detach();
    }

    /// Fără niciun film (fără internet) nu ținem minte nimic: se cer din nou la
    /// următorul clic pe Acasă.
    fn season_found(&mut self, found: SeasonFilms, cx: &mut Context<Self>) {
        eprintln!("noctura: {} filme de sărbători", found.films.len());
        if found.films.is_empty() {
            return;
        }
        self.movies.season = Some(found);
        self.refresh_shelves();
        self.fetch_shelf_thumbs(cx);
        cx.notify();
    }
}
