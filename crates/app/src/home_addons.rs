//! Rândurile cu cele populare din add-on-uri pe Acasă: filmele și serialele
//! populare (Cinemeta, cu sursele de la Torrentio). Le iau din ce au cerut deja
//! ecranele Filme și Seriale, ca Acasă să nu ceară cataloagele a doua oară.
//! Fiecare rând arată 20 dintr-o grămadă mai mare și începe în alt loc la fiecare
//! pornire (`seed`), ca să nu fie mereu aceleași.

use crate::catalog::{Card, ROW_ALL, Shelf};
use crate::home_mix::rotated;
use crate::home_order::Row;
use crate::lang::tr;
use crate::movies_list::{MoviesState, addon_card};
use crate::series::SeriesState;

/// Din câte titluri populare se alege pe Acasă: cam primele trei pagini din catalog.
const POOL: usize = 60;

pub fn popular_rows(movies: &MoviesState, series: &SeriesState, seed: u64) -> Vec<Row> {
    let mut films = Vec::new();
    for movie in movies.found.addons.iter().chain(&movies.more) {
        films.push(addon_card(movie));
    }
    let mut shows = series.popular.clone();
    shows.extend(series.more.iter().cloned());
    let mut rows = Vec::new();
    push(
        &mut rows,
        "Filme populare",
        popular_order(films, seed / 3),
        0.8,
    );
    push(
        &mut rows,
        "Seriale populare",
        popular_order(shows, seed / 5),
        0.6,
    );
    rows
}

/// Primele `POOL` titluri se rotesc, ca Acasă să arate altele la fiecare clic;
/// după ele vin restul, în ordinea catalogului, pentru pagina rândului.
fn popular_order(mut cards: Vec<Card>, seed: u64) -> Vec<Card> {
    let rest = cards.split_off(POOL.min(cards.len()));
    let mut ordered = rotated(cards, seed);
    ordered.extend(rest);
    ordered
}

/// Rândurile goale lipsesc; celelalte primesc numele în limba aplicației.
fn push(rows: &mut Vec<Row>, name: &'static str, mut cards: Vec<Card>, weight: f32) {
    if cards.is_empty() {
        return;
    }
    cards.truncate(ROW_ALL);
    let shelf = Shelf::new(tr(name), cards);
    rows.push(Row { shelf, weight });
}
