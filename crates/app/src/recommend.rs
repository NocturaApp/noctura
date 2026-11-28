//! „Recomandate pentru tine”: genurile filmelor pornite (`taste.rs`) se numără, iar
//! fiecare film nevăzut primește suma genurilor lui. Câștigă cel cu cele mai multe
//! potriviri; la egalitate rămâne ordinea de pe ecranul Filme, adică întâi cele
//! populare. Totul din ce știe deja ecranul Filme, fără cereri noi pe internet.

use std::collections::{HashMap, HashSet};

use crate::catalog::Card;
use crate::found_cards::card_of;
use crate::movies_list::{MoviesState, addon_card};

/// Câte filme potrivite păstrăm; rândul de pe Acasă arată 20, din alt loc la fiecare pornire.
const MOST: usize = 40;

pub fn recommended(movies: &MoviesState, seen: &[String]) -> Vec<Card> {
    let genres = genres_by_id(movies);
    let mut liked: HashMap<&str, u32> = HashMap::new();
    for id in seen {
        for genre in genres.get(id).into_iter().flatten() {
            *liked.entry(genre.as_str()).or_default() += 1;
        }
    }
    let mut scored: Vec<(u32, Card)> = Vec::new();
    for card in candidates(movies) {
        let id = card.item.id.to_string();
        if seen.contains(&id) {
            continue;
        }
        let mut score = 0;
        for genre in genres.get(&id).into_iter().flatten() {
            score += liked.get(genre.as_str()).copied().unwrap_or(0);
        }
        if score > 0 {
            scored.push((score, card));
        }
    }
    // `sort_by` păstrează ordinea celor egale: cele populare rămân în față.
    scored.sort_by(|a, b| b.0.cmp(&a.0));
    let mut cards = Vec::new();
    for (_, card) in scored.into_iter().take(MOST) {
        cards.push(card);
    }
    cards
}

/// Genurile fiecărui film: la add-on-uri le are filmul, iar la archive.org sunt
/// genurile în căutarea cărora a apărut.
fn genres_by_id(movies: &MoviesState) -> HashMap<String, Vec<String>> {
    let mut genres: HashMap<String, Vec<String>> = HashMap::new();
    for movie in &movies.found.addons {
        genres.insert(movie.id.clone(), movie.genres.clone());
    }
    for (genre, items) in &movies.found.archive {
        for item in items {
            genres
                .entry(item.id.clone())
                .or_default()
                .push(genre.clone());
        }
    }
    genres
}

/// Filmele din add-on-uri, apoi cele de pe archive.org în ordinea genurilor, o dată fiecare.
fn candidates(movies: &MoviesState) -> Vec<Card> {
    let mut cards: Vec<Card> = Vec::new();
    let mut known: HashSet<&str> = HashSet::new();
    for movie in &movies.found.addons {
        if known.insert(&movie.id) {
            cards.push(addon_card(movie));
        }
    }
    for def in &movies.genres {
        for item in movies.found.archive.get(&def.id).into_iter().flatten() {
            if known.insert(&item.id) {
                cards.push(card_of(&item.id, &item.title, item.year));
            }
        }
    }
    cards
}
