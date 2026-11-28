//! Rândurile pe perioade: „Filme din anii '90”, „Filme din anii 2000”, „Clasice”
//! (tot ce e dinainte de 1970). Deceniul preferat (din profil) iese mai des, dar
//! la fiecare pornire se alege și altul, ca omul să dea și peste filme din alte vremuri.

use std::collections::BTreeMap;

use crate::catalog::Shelf;
use crate::film::{Film, film_card};
use crate::film_pool::Pool;
use crate::jitter::jitter;
use crate::lang::tr;
use crate::profile::Profile;
use crate::rank::done;
use crate::taste::Taste;

/// Tot ce e mai vechi intră la „Clasice”.
const CLASSIC_BEFORE: u32 = 1970;
const ROWS: usize = 2;
const ROW_LEAST: usize = 8;
const ROW_MOST: usize = 20;

/// Rândurile alese, fiecare cu cât îi plac omului anii lui (pentru `home_order.rs`).
pub fn era_shelves(pool: &Pool, profile: &Profile, taste: &Taste, seed: u64) -> Vec<(Shelf, f32)> {
    let mut eras: BTreeMap<u32, Vec<&Film>> = BTreeMap::new();
    for film in &pool.films {
        let (Some(year), false) = (film.year, film.kind == "series") else {
            continue;
        };
        if !done(taste.note_of(&film.id)) {
            let decade = (year / 10 * 10).max(CLASSIC_BEFORE - 10);
            eras.entry(decade).or_default().push(film);
        }
    }
    let mut picked: Vec<(f32, u32, Vec<&Film>)> = Vec::new();
    for (decade, films) in eras {
        if films.len() >= ROW_LEAST {
            let like = profile.like(&format!("y:{decade}")).clamp(0., 3.);
            picked.push((like + 2. * jitter(seed, &decade.to_string()), decade, films));
        }
    }
    picked.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut shelves = Vec::new();
    for (score, decade, mut films) in picked.into_iter().take(ROWS) {
        films.sort_by(|a, b| jitter(seed, &b.id).total_cmp(&jitter(seed, &a.id)));
        let cards = films
            .iter()
            .take(ROW_MOST)
            .map(|film| film_card(film))
            .collect();
        let shelf = Shelf {
            name: era_name(decade).into(),
            cards,
        };
        shelves.push((shelf, score / 3.));
    }
    shelves
}

fn era_name(decade: u32) -> String {
    if decade < CLASSIC_BEFORE {
        return tr("Clasice").to_string();
    }
    let label = match decade < 2000 {
        true => format!("'{:02}", decade % 100),
        false => decade.to_string(),
    };
    tr("Filme din anii {}").replace("{}", &label)
}
