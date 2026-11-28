//! Rândurile de pe Acasă cu titluri din add-on-uri: „Recomandate pentru tine”
//! (`recommend.rs`), filmele și serialele populare (Cinemeta, cu sursele de la
//! Torrentio). Le iau din ce au cerut deja ecranele Filme și Seriale, ca Acasă să
//! nu ceară cataloagele a doua oară. Fiecare rând arată 20 dintr-o grămadă mai
//! mare și începe în alt loc la fiecare pornire (`seed`), ca să nu fie mereu aceleași.

use crate::catalog::{Card, Shelf};
use crate::home_mix::rotated;
use crate::lang::tr;
use crate::movies_list::{MoviesState, addon_card};
use crate::recommend::recommended;
use crate::series::SeriesState;

/// Câte titluri pe rând: restul sunt pe ecranele Filme și Seriale.
const SHELF_MOST: usize = 20;
/// Din câte titluri populare se alege: cam primele trei pagini din catalog.
const POOL: usize = 60;

pub fn addon_shelves(
    movies: &MoviesState,
    series: &SeriesState,
    seen: &[String],
    seed: u64,
) -> Vec<Shelf> {
    let mut films = Vec::new();
    for movie in movies.found.addons.iter().chain(&movies.more).take(POOL) {
        films.push(addon_card(movie));
    }
    let mut shows = Vec::new();
    for card in series.popular.iter().chain(&series.more).take(POOL) {
        shows.push(card.clone());
    }
    let mut shelves = Vec::new();
    push(
        &mut shelves,
        "Recomandate pentru tine",
        recommended(movies, seen),
        seed,
    );
    push(&mut shelves, "Filme populare", films, seed / 3);
    push(&mut shelves, "Seriale populare", shows, seed / 5);
    shelves
}

/// Rândurile goale lipsesc; celelalte primesc numele în limba aplicației.
fn push(shelves: &mut Vec<Shelf>, name: &'static str, cards: Vec<Card>, seed: u64) {
    if cards.is_empty() {
        return;
    }
    let mut cards = rotated(cards, seed);
    cards.truncate(SHELF_MOST);
    shelves.push(Shelf {
        name: tr(name).into(),
        cards,
    });
}
