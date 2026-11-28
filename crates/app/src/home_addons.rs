//! Rândurile de pe Acasă cu titluri din add-on-uri: „Recomandate pentru tine”
//! (`recommend.rs`), filmele și serialele populare (Cinemeta, cu sursele de la Torrentio). Le iau din ce au cerut deja ecranele
//! Filme și Seriale, ca Acasă să nu ceară cataloagele a doua oară.

use crate::catalog::{Card, Shelf};
use crate::lang::tr;
use crate::movies_list::{MoviesState, addon_card};
use crate::recommend::recommended;
use crate::series::SeriesState;

/// Câte titluri pe rând: restul sunt pe ecranele Filme și Seriale.
const SHELF_MOST: usize = 20;

pub fn addon_shelves(movies: &MoviesState, series: &SeriesState, seen: &[String]) -> Vec<Shelf> {
    let mut films = Vec::new();
    for movie in movies.found.addons.iter().take(SHELF_MOST) {
        films.push(addon_card(movie));
    }
    let mut shows: Vec<Card> = Vec::new();
    for card in series.popular.iter().take(SHELF_MOST) {
        shows.push(card.clone());
    }
    let mut shelves = Vec::new();
    let picks = recommended(movies, seen);
    if !picks.is_empty() {
        shelves.push(Shelf {
            name: tr("Recomandate pentru tine").into(),
            cards: picks,
        });
    }
    if !films.is_empty() {
        shelves.push(Shelf {
            name: tr("Filme populare").into(),
            cards: films,
        });
    }
    if !shows.is_empty() {
        shelves.push(Shelf {
            name: tr("Seriale populare").into(),
            cards: shows,
        });
    }
    shelves
}
