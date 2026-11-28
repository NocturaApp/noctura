//! Rândurile cu cele populare din add-on-uri pe Acasă: filmele și serialele
//! populare (Cinemeta, cu sursele de la Torrentio). Le iau din ce au cerut deja
//! ecranele Filme și Seriale, ca Acasă să nu ceară cataloagele a doua oară.
//! Fiecare rând arată 20 dintr-o grămadă mai mare și începe în alt loc la fiecare
//! pornire (`seed`), ca să nu fie mereu aceleași.

use crate::catalog::{Card, Shelf};
use crate::home_mix::rotated;
use crate::home_order::Row;
use crate::lang::tr;
use crate::movies_list::{MoviesState, addon_card};
use crate::series::SeriesState;

/// Câte titluri pe rând: restul sunt pe ecranele Filme și Seriale.
const SHELF_MOST: usize = 20;
/// Din câte titluri populare se alege: cam primele trei pagini din catalog.
const POOL: usize = 60;

pub fn popular_rows(movies: &MoviesState, series: &SeriesState, seed: u64) -> Vec<Row> {
    let mut films = Vec::new();
    for movie in movies.found.addons.iter().chain(&movies.more).take(POOL) {
        films.push(addon_card(movie));
    }
    let mut shows = Vec::new();
    for card in series.popular.iter().chain(&series.more).take(POOL) {
        shows.push(card.clone());
    }
    let mut rows = Vec::new();
    push(&mut rows, "Filme populare", rotated(films, seed / 3), 0.8);
    push(&mut rows, "Seriale populare", rotated(shows, seed / 5), 0.6);
    rows
}

/// Rândurile goale lipsesc; celelalte primesc numele în limba aplicației.
fn push(rows: &mut Vec<Row>, name: &'static str, mut cards: Vec<Card>, weight: f32) {
    if cards.is_empty() {
        return;
    }
    cards.truncate(SHELF_MOST);
    let shelf = Shelf {
        name: tr(name).into(),
        cards,
    };
    rows.push(Row { shelf, weight });
}
