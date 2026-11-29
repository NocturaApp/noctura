//! Filmele studiourilor preferate, ca parte din `Noctura`: după ce se știu
//! studiourile filmelor văzute (`noctura_studios.rs`), pe fundal. Ce vine intră
//! în lista de titluri (`film_pool.rs`), de unde ajunge în „Recomandate pentru
//! tine” și în rândul „De la X”, cu aceleași reguli ca orice alt film.

use futures::channel::oneshot;
use gpui::Context;

use crate::favorite_studios::favorite_studios;
use crate::film::Film;
use crate::noctura::Noctura;
use crate::studio_films::fetch_studio_films;

impl Noctura {
    pub fn fetch_studio_films(&mut self, cx: &mut Context<Self>) {
        let studios = favorite_studios(&self.taste_profile(), &self.movies.studios_known);
        let (Some(web), false) = (&self.web, studios.is_empty()) else {
            return;
        };
        let (answer, receiver) = oneshot::channel();
        let http = web.http.clone();
        web.runtime.spawn(async move {
            let _ = answer.send(fetch_studio_films(http, studios).await);
        });
        cx.spawn(async move |noctura, cx| {
            let films = receiver.await.unwrap_or_default();
            let _ = noctura.update(cx, |noctura, cx| noctura.studio_films_found(films, cx));
        })
        .detach();
    }

    fn studio_films_found(&mut self, films: Vec<Film>, cx: &mut Context<Self>) {
        eprintln!("noctura: {} filme ale studiourilor preferate", films.len());
        if films.is_empty() {
            return;
        }
        self.movies.studio_films.extend(films);
        self.refresh_shelves();
        self.fetch_shelf_thumbs(cx);
        cx.notify();
    }
}
