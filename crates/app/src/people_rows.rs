//! Rândurile „Cu Tom Hanks” și „Regizat de Christopher Nolan”: oamenii din
//! filmele care i-au plăcut omului (cei cu scor mare în profil), dacă știm destule
//! titluri nepornite cu ei. Altele la fiecare pornire, dintre primii câțiva.
//! Rândul „De la Pixar” (`studio_rows.rs`) se face la fel.

use crate::catalog::Shelf;
use crate::film::{Film, film_card};
use crate::film_pool::Pool;
use crate::jitter::jitter;
use crate::lang::tr;
use crate::profile::Profile;
use crate::rank::done;
use crate::taste::Taste;

/// Un actor dintr-un singur film văzut pe jumătate nu ajunge.
const LIKED_ENOUGH: f32 = 1.;
const LOOKED_AT: usize = 5;
const ROWS: usize = 2;
const ROW_LEAST: usize = 5;
const ROW_MOST: usize = 20;

pub fn people_shelves(pool: &Pool, profile: &Profile, taste: &Taste, seed: u64) -> Vec<Shelf> {
    let mut people: Vec<(f32, &str)> = Vec::new();
    for (key, like) in &profile.likes {
        let person = key.starts_with("c:") || key.starts_with("d:");
        if person && *like >= LIKED_ENOUGH {
            people.push((*like, key));
        }
    }
    people.sort_by(|a, b| b.0.total_cmp(&a.0));
    people.truncate(LOOKED_AT);
    people.sort_by(|a, b| jitter(seed, b.1).total_cmp(&jitter(seed, a.1)));
    let mut shelves = Vec::new();
    for (_, key) in people {
        if shelves.len() == ROWS {
            break;
        }
        if let Some(shelf) = person_shelf(key, pool, taste) {
            shelves.push(shelf);
        }
    }
    shelves
}

pub fn person_shelf(key: &str, pool: &Pool, taste: &Taste) -> Option<Shelf> {
    let (kind, name) = key.split_once(':')?;
    let mut shown_name = None;
    let mut cards = Vec::new();
    for film in &pool.films {
        let Some(found) = named(film, kind, name) else {
            continue;
        };
        shown_name.get_or_insert(found);
        if !done(taste.note_of(&film.id)) && cards.len() < ROW_MOST {
            cards.push(film_card(film));
        }
    }
    if cards.len() < ROW_LEAST {
        return None;
    }
    let heading = match kind {
        "d" => tr("Regizat de {}"),
        "p" => tr("De la {}"),
        _ => tr("Cu {}"),
    };
    Some(Shelf {
        name: heading.replace("{}", &shown_name?).into(),
        cards,
    })
}

/// Numele scris ca în catalog („Tom Hanks”), dacă omul (sau studioul) e în filmul acesta.
fn named(film: &Film, kind: &str, name: &str) -> Option<String> {
    let list = match kind {
        "d" => &film.directors,
        "p" => &film.studios,
        _ => &film.cast,
    };
    list.iter()
        .find(|person| person.to_lowercase() == name)
        .cloned()
}
