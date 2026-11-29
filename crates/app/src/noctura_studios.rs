//! Studiourile filmelor atinse, ca parte din `Noctura`: o dată pe pornire, pe
//! fundal, cerute la TMDB (`tmdb_studios.rs`, ținute pe disc pe film). Intră în
//! trăsăturile filmelor (`film-facts.json`), de unde profilul face cheile `p:`;
//! apoi se aduc filmele studiourilor preferate (`noctura_studio_films.rs`).
//! Dacă TMDB nu răspunde sau refuză cheia, nu se schimbă nimic.

use std::collections::HashMap;

use futures::channel::oneshot;
use futures::future::join_all;
use gpui::Context;

use crate::film::Film;
use crate::noctura::Noctura;
use crate::tmdb_studios::{Studio, cached_studios};

/// Cele mai noi atinse; restul contează oricum puțin în profil (`fade`).
const LATEST: usize = 50;

impl Noctura {
    pub fn fetch_studios(&mut self, cx: &mut Context<Self>) {
        if self.kids() || self.movies.studios_asked {
            return;
        }
        let Some(web) = &self.web else {
            return;
        };
        self.movies.studios_asked = true;
        let ids = self.films_for_studios();
        let (answer, receiver) = oneshot::channel();
        let http = web.http.clone();
        web.runtime.spawn(async move {
            let mut waiting = Vec::new();
            for id in &ids {
                waiting.push(cached_studios(&http, id));
            }
            let studios = join_all(waiting).await;
            let found: Found = ids.iter().cloned().zip(studios).collect();
            let _ = answer.send(found);
        });
        cx.spawn(async move |noctura, cx| {
            let found = receiver.await.unwrap_or_default();
            let _ = noctura.update(cx, |noctura, cx| noctura.studios_found(found, cx));
        })
        .detach();
    }

    /// Filmele din add-on-uri (`tt…`); TMDB nu știe serialele după id-ul ăsta.
    fn films_for_studios(&self) -> Vec<String> {
        let mut ids = Vec::new();
        for note in &self.taste.films {
            let film = self.taste.facts.get(&note.id);
            if note.id.starts_with("tt") && film.is_some_and(|film| film.kind == "movie") {
                ids.push(note.id.clone());
            }
        }
        ids.truncate(LATEST);
        ids
    }

    fn studios_found(&mut self, found: Found, cx: &mut Context<Self>) {
        learn_studios(&mut self.taste.facts, &mut self.movies.studios_known, found);
        eprintln!(
            "noctura: {} studiouri știute",
            self.movies.studios_known.len()
        );
        self.save_taste_soon();
        self.fetch_studio_films(cx);
    }
}

/// Fiecare film cu studiourile lui; `None` când TMDB n-a răspuns.
pub type Found = Vec<(String, Option<Vec<Studio>>)>;

/// Un film fără răspuns rămâne cum era; `known` adună id-urile pentru TMDB.
pub fn learn_studios(
    facts: &mut HashMap<String, Film>,
    known: &mut HashMap<String, Studio>,
    found: Found,
) {
    for (id, studios) in found {
        let (Some(studios), Some(film)) = (studios, facts.get_mut(&id)) else {
            continue;
        };
        film.studios.clear();
        for studio in studios {
            film.studios.push(studio.name.clone());
            known.insert(studio.name.to_lowercase(), studio);
        }
    }
}
