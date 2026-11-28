//! Ce vede profilul „Copii”: doar titlurile pe care Cinemeta le pune la
//! Animation sau Family și nu și la Horror, Thriller, Crime sau War. Cine nu are
//! genurile de la Cinemeta (archive.org, un catalog fără genuri) nu apare: la
//! copii, un titlu necunoscut e mai bine lipsă decât nepotrivit.

use std::collections::{HashMap, HashSet};

use crate::catalog::Card;
use crate::discover_fetch::FoundRow;
use crate::film::Film;
use crate::home_order::Row;

/// Cel puțin unul dintre ele trebuie să fie printre genuri.
pub const WANTED: [&str; 2] = ["Animation", "Family"];
/// Niciunul dintre ele nu are voie să fie printre genuri.
pub const BANNED: [&str; 4] = ["Horror", "Thriller", "Crime", "War"];

pub fn genres_ok(genres: &[String]) -> bool {
    let has = |name: &str| genres.iter().any(|genre| genre.eq_ignore_ascii_case(name));
    let wanted = WANTED.iter().any(|name| has(name));
    let banned = BANNED.iter().any(|name| has(name));
    wanted && !banned
}

/// Genurile unui film de pe archive.org sunt ale căutării noastre, nu de la Cinemeta.
pub fn film_ok(film: &Film) -> bool {
    film.kind != "archive" && genres_ok(&film.genres)
}

/// Id-urile potrivite dintre titlurile cu genuri de la Cinemeta: categoriile
/// aduse acum și titlurile atinse de profil (`film-facts.json`).
pub fn kids_ids(rows: &[FoundRow], facts: &HashMap<String, Film>) -> HashSet<String> {
    let mut ids = HashSet::new();
    for row in rows {
        for film in &row.films {
            if film_ok(film) {
                ids.insert(film.id.clone());
            }
        }
    }
    for film in facts.values() {
        if film_ok(film) {
            ids.insert(film.id.clone());
        }
    }
    ids
}

pub fn kids_cards(cards: &mut Vec<Card>, allowed: &HashSet<String>) {
    cards.retain(|card| allowed.contains(card.item.id.as_ref()));
}

/// Rândurile de pe Acasă doar cu titluri potrivite; cele rămase goale pleacă.
pub fn kids_rows(rows: &mut Vec<Row>, allowed: &HashSet<String>) {
    for row in rows.iter_mut() {
        kids_cards(&mut row.shelf.cards, allowed);
    }
    rows.retain(|row| !row.shelf.cards.is_empty());
}
