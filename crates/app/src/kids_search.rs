//! Căutarea la profilul „Copii”. Cinemeta nu trimite genurile în rezultatele
//! căutării, așa că pentru fiecare titlu necunoscut le cerem din detaliile lui
//! (care rămân și pe disc, `stremio_cache.rs`). Titlul apare abia când știm că e
//! potrivit (`kids.rs`); cele de pe archive.org n-au genuri Cinemeta și lipsesc.

use futures::channel::oneshot;
use gpui::Context;

use crate::catalog::{Card, Origin};
use crate::kids::genres_ok;
use crate::noctura::Noctura;
use crate::stremio_cache::load_stremio;

impl Noctura {
    /// Din `search_done`: ce știm deja că e potrivit; restul își așteaptă genurile.
    pub fn kids_search(&mut self, cards: Vec<Card>, cx: &mut Context<Self>) -> Vec<Card> {
        if !self.kids() {
            return cards;
        }
        self.viewers.waiting.clear();
        let mut shown = Vec::new();
        for card in cards {
            if self.viewers.allowed.contains(card.item.id.as_ref()) {
                shown.push(card);
            } else if let Origin::Addon { kind } = &card.item.origin {
                self.ask_genres(&card.item.id, kind, cx);
                self.viewers.waiting.push(card);
            }
        }
        shown
    }

    fn ask_genres(&self, id: &str, kind: &str, cx: &mut Context<Self>) {
        let Some(web) = &self.web else {
            return;
        };
        let (answer, receiver) = oneshot::channel();
        let (http, addon) = (web.http.clone(), crate::cinemeta::addon());
        let (kind, asked) = (kind.to_string(), id.to_string());
        web.runtime.spawn(async move {
            let genres = match load_stremio(&http, &addon, &kind, &asked).await {
                Ok(found) => found.genre_list(),
                Err(_) => Vec::new(),
            };
            let _ = answer.send(genres);
        });
        let (id, turn) = (id.to_string(), self.search.turn);
        cx.spawn(async move |noctura, cx| {
            let genres = receiver.await.unwrap_or_default();
            let _ = noctura.update(cx, |noctura, cx| {
                noctura.kids_genres_ready(&id, turn, &genres, cx)
            });
        })
        .detach();
    }

    /// Genurile au venit; o căutare mai nouă le ignoră.
    fn kids_genres_ready(
        &mut self,
        id: &str,
        turn: usize,
        genres: &[String],
        cx: &mut Context<Self>,
    ) {
        let waiting = &self.viewers.waiting;
        let Some(index) = waiting.iter().position(|card| card.item.id.as_ref() == id) else {
            return;
        };
        if self.search.turn != turn {
            return;
        }
        let card = self.viewers.waiting.remove(index);
        if !genres_ok(genres) {
            return;
        }
        self.viewers.allowed.insert(id.to_string());
        self.fetch_card_thumbs(std::slice::from_ref(&card), cx);
        self.search.results.push(card);
        cx.notify();
    }
}
