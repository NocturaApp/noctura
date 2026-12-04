//! Rândurile pe genuri de pe Acasă, ca la Netflix: „Comedie”, „Groază” și așa mai
//! departe, din filmele add-on-urilor și de pe archive.org. La fiecare pornire a
//! aplicației (`seed`) se aleg alte genuri, în altă ordine, și fiecare rând începe
//! în alt loc, așa că Acasă nu arată mereu la fel. Un film apare o singură dată
//! pe Acasă (`taken`), ca rândurile să nu se repete între ele.

use crate::catalog::{ROW_ALL, ROW_MOST};
use std::collections::HashSet;

use crate::catalog::{Card, Shelf};
use crate::found_cards::card_of;
use crate::movie_genres::GenreDef;
use crate::movies_list::{MoviesState, addon_card};

/// Câte rânduri pe genuri; restul genurilor vin la pornirea următoare.
const GENRE_ROWS: usize = 6;
/// Un rând cu mai puțin de atât pare gol.
const ROW_LEAST: usize = 6;

pub fn genre_shelves(movies: &MoviesState, seed: u64, taken: &mut HashSet<String>) -> Vec<Shelf> {
    let mut defs = movies.genres.clone();
    let turn = turn_of(seed, defs.len());
    defs.rotate_left(turn);
    let mut shelves = Vec::new();
    for (index, def) in defs.iter().enumerate() {
        if shelves.len() == GENRE_ROWS {
            break;
        }
        let row_seed = seed.wrapping_add(index as u64 * 7);
        let cards = genre_cards(movies, def, row_seed, taken);
        if cards.len() < ROW_LEAST {
            continue;
        }
        // Doar ce se vede pe Acasă; pagina rândului le poate avea și pe celelalte.
        for card in cards.iter().take(ROW_MOST) {
            taken.insert(card.item.id.to_string());
        }
        shelves.push(Shelf::new(def.title.current().to_string(), cards));
    }
    shelves
}

/// Întâi filmele din add-on-uri (cele noi), apoi cele de pe archive.org; fiecare
/// grup începe în alt loc, dar rămân în ordinea lor.
fn genre_cards(
    movies: &MoviesState,
    def: &GenreDef,
    seed: u64,
    taken: &HashSet<String>,
) -> Vec<Card> {
    let mut fresh = Vec::new();
    for movie in movies.found.addons.iter().chain(&movies.more) {
        if movie.genres.contains(&def.id) && !taken.contains(&movie.id) {
            fresh.push(addon_card(movie));
        }
    }
    let mut old = Vec::new();
    for item in movies.found.archive.get(&def.id).into_iter().flatten() {
        if !taken.contains(&item.id) {
            old.push(card_of(&item.id, &item.title, item.year));
        }
    }
    let mut cards = rotated(fresh, seed);
    cards.extend(rotated(old, seed));
    cards.truncate(ROW_ALL);
    cards
}

/// Lista pornită din alt loc, după `seed`; capătul trece la început.
pub fn rotated(mut cards: Vec<Card>, seed: u64) -> Vec<Card> {
    let turn = turn_of(seed, cards.len());
    cards.rotate_left(turn);
    cards
}

fn turn_of(seed: u64, len: usize) -> usize {
    match len {
        0 => 0,
        _ => (seed % len as u64) as usize,
    }
}
