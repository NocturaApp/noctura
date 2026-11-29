//! Căutarea din nou a filmelor, pe runtime-ul din `web.rs`: câte o căutare pe
//! archive.org pentru fiecare gen și cataloagele add-on-urilor instalate, toate odată.
//! Fiecare răspuns înlocuiește doar partea lui; unul care n-a mers lasă ce era. La
//! final, totul se scrie pe disc pentru pornirea următoare.

use futures::StreamExt;
use futures::channel::mpsc;
use gpui::Context;

use crate::found_cards::card_of;
use crate::home_rows::{RowItem, row_items};
use crate::movies_addons::browse_addons;
use crate::movies_disk::{AddonMovie, save_movies};
use crate::movies_list::addon_card;
use crate::noctura::Noctura;
use crate::paging::Paging;
use crate::web_search::search_one;

/// Câte titluri ținem dintr-un gen: o pagină de căutare e de 50.
const GENRE_MOST: usize = 40;

/// Ce trimit înapoi căutările.
enum Arrived {
    Genre(String, anyhow::Result<Vec<RowItem>>),
    Addons(Option<(Vec<AddonMovie>, usize)>),
}

impl Noctura {
    pub fn search_movies(&self, source: String, cx: &mut Context<Self>) {
        let Some(web) = &self.web else {
            return;
        };
        let (done, mut arrived) = mpsc::unbounded::<Arrived>();
        // Genurile se caută pe archive.org (`genres.json`); oprit, rămân doar add-on-urile.
        let genres = match self.archive_on() {
            true => self.movies.genres.as_slice(),
            false => &[],
        };
        for def in genres {
            let (searcher, done) = (web.searcher.clone(), done.clone());
            let (id, query, source) = (def.id.clone(), def.query.clone(), source.clone());
            web.runtime.spawn(async move {
                let found = search_one(searcher, source, query).await;
                let items = found.map(|results| row_items(&results, GENRE_MOST));
                let _ = done.unbounded_send(Arrived::Genre(id, items));
            });
        }
        let (http, addons) = (web.http.clone(), self.browse_list());
        let defs = self.movies.genres.clone();
        web.runtime.spawn(async move {
            let movies = browse_addons(http, addons, defs, 0).await;
            let _ = done.unbounded_send(Arrived::Addons(movies));
        });
        cx.spawn(async move |noctura, cx| {
            while let Some(news) = arrived.next().await {
                if noctura
                    .update(cx, |noctura, cx| noctura.movies_arrived(news, cx))
                    .is_err()
                {
                    return;
                }
            }
            let _ = noctura.update(cx, |noctura, _| noctura.save_movies());
        })
        .detach();
    }

    /// Miniaturile se cer doar pentru titlurile sosite acum; restul sunt cerute deja.
    fn movies_arrived(&mut self, news: Arrived, cx: &mut Context<Self>) {
        let mut fresh = Vec::new();
        match news {
            Arrived::Genre(id, Ok(items)) if !items.is_empty() => {
                eprintln!("noctura: genul „{id}”: {} titluri", items.len());
                for item in &items {
                    fresh.push(card_of(&item.id, &item.title, item.year));
                }
                self.movies.found.archive.insert(id, items);
            }
            Arrived::Genre(id, Ok(_)) => eprintln!("noctura: genul „{id}” n-a găsit nimic"),
            Arrived::Genre(id, Err(error)) => {
                eprintln!("noctura: genul „{id}” n-a mers: {error:#}")
            }
            Arrived::Addons(Some((movies, step))) => {
                eprintln!("noctura: filme din add-on-uri: {}", movies.len());
                for movie in &movies {
                    fresh.push(addon_card(movie));
                }
                self.movies.found.addons = movies;
                // Paginile de dinainte erau ale listei vechi.
                self.movies.more.clear();
                self.movies.paging = Paging::first(step);
                // Și rândul „Filme populare” de pe Acasă.
                self.refresh_shelves();
                self.pick_featured(cx);
            }
            Arrived::Addons(None) => eprintln!("noctura: niciun catalog de add-on n-a răspuns"),
        }
        // Un gen cerut înainte ca sursa să fie oprită poate sosi abia acum.
        self.forget_archive();
        self.fetch_card_thumbs(&fresh, cx);
        cx.notify();
    }

    /// Pe runtime, nu pe firul ferestrei.
    fn save_movies(&self) {
        let Some(web) = &self.web else {
            return;
        };
        let saved = self.movies.found.clone();
        web.runtime.spawn(async move { save_movies(&saved) });
    }
}
