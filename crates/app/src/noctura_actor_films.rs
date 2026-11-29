//! Filmele actorilor preferați, ca parte din `Noctura`: cerute odată cu categoriile
//! (`noctura_discover.rs`), pe fundal, așa că Acasă nu le așteaptă. Fiecare actor
//! se caută o singură dată pe pornire. Ce vine intră în lista de titluri
//! (`film_pool.rs`), de unde ajunge în „Recomandate pentru tine” și în rândurile
//! „Cu X”, cu aceleași reguli ca orice alt film.

use futures::channel::oneshot;
use gpui::Context;

use crate::actor_films::fetch_actor_films;
use crate::favorite_actors::favorite_actors;
use crate::film::Film;
use crate::noctura::Noctura;

impl Noctura {
    pub fn fetch_actor_films(&mut self, cx: &mut Context<Self>) {
        if self.kids() {
            return;
        }
        let mut names = Vec::new();
        for name in favorite_actors(&self.taste_profile()) {
            if self.movies.actors_asked.insert(name.clone()) {
                names.push(name);
            }
        }
        let (Some(web), false) = (&self.web, names.is_empty()) else {
            return;
        };
        let (answer, receiver) = oneshot::channel();
        let http = web.http.clone();
        web.runtime.spawn(async move {
            let _ = answer.send(fetch_actor_films(http, names).await);
        });
        cx.spawn(async move |noctura, cx| {
            let films = receiver.await.unwrap_or_default();
            let _ = noctura.update(cx, |noctura, cx| noctura.actor_films_found(films, cx));
        })
        .detach();
    }

    fn actor_films_found(&mut self, films: Vec<Film>, cx: &mut Context<Self>) {
        eprintln!("noctura: {} filme ale actorilor preferați", films.len());
        if films.is_empty() {
            return;
        }
        self.movies.actor_films.extend(films);
        self.refresh_shelves();
        self.fetch_shelf_thumbs(cx);
        cx.notify();
    }
}
