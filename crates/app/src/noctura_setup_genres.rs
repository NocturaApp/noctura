//! Filmele genurilor alese la „Ce-ți place?”. Catalogul de la pornire are doar
//! câteva genuri, luate la întâmplare, deci pentru un gen bifat cerem de la
//! Cinemeta lista lui de filme populare; grila se refă când sosește.

use futures::channel::oneshot;
use gpui::Context;

use crate::discover_fetch::{FoundRow, discover};
use crate::discover_plan::{Shape, ask};
use crate::genre_names::genre_title;
use crate::noctura::Noctura;

impl Noctura {
    pub fn fetch_setup_genre(&mut self, genre: &str, cx: &mut Context<Self>) {
        if self.setup.genre_rows.iter().any(|row| row.ask.genre == genre) {
            return;
        }
        let Some(web) = &self.web else {
            return;
        };
        let asks = vec![ask("movie", "top", genre, genre_title(genre), Shape::Genre)];
        let (answer, receiver) = oneshot::channel();
        let http = web.http.clone();
        web.runtime.spawn(async move {
            let _ = answer.send(discover(http, asks).await);
        });
        cx.spawn(async move |noctura, cx| {
            let rows = receiver.await.unwrap_or_default();
            let _ = noctura.update(cx, |noctura, cx| noctura.setup_genre_found(rows, cx));
        })
        .detach();
    }

    fn setup_genre_found(&mut self, rows: Vec<FoundRow>, cx: &mut Context<Self>) {
        for mut row in rows {
            let genre = row.ask.genre.clone();
            if self.setup.genre_rows.iter().any(|known| known.ask.genre == genre) {
                continue;
            }
            // Cinemeta nu trece mereu genul cerut printre genurile filmului.
            for film in &mut row.films {
                if !film.genres.contains(&genre) {
                    film.genres.push(genre.clone());
                }
            }
            self.setup.genre_rows.push(row);
        }
        self.fetch_setup_thumbs(cx);
        cx.notify();
    }
}
