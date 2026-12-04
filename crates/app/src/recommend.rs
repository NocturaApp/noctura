//! „Recomandate pentru tine”: fiecare film nepornit primește un scor (`rank.rs`):
//! potrivirea cu profilul, atracția și oboseala, plus noroc (`recommend_luck.rs`),
//! ca rândul să nu fie același la fiecare reîmprospătare. Apoi se aleg variat
//! (`diversify.rs`), iar din loc în loc intră câte un film bine cotat din afara
//! gusturilor de până acum, ca omul să descopere și altceva. Înainte de toate,
//! `recommend_rules.rs` scoate ce n-are ce căuta aici (archive.org, fără afiș,
//! fără notă, mult prea vechi).

use crate::catalog::Card;
use crate::catalog::{ROW_ALL, ROW_MOST};
use crate::diversify::diversified;
use crate::film::{Film, film_card};
use crate::film_pool::Pool;
use crate::jitter::jitter;
use crate::profile::Profile;
use crate::rank::{appeal, fatigue, known, taste_match};
use crate::recommend_luck::add_luck;
use crate::recommend_rules::rules;
use crate::taste::Taste;

/// Pe locurile acestea intră un film de descoperit.
const EXPLORE_AT: [usize; 3] = [4, 10, 16];

/// `now` e în secunde: din el iese anul, ca filmele abia ieșite să treacă fără notă.
pub fn recommended(
    pool: &Pool,
    profile: &Profile,
    taste: &Taste,
    seed: u64,
    now: u64,
) -> Vec<Card> {
    if profile.is_empty() {
        return Vec::new();
    }
    let rules = rules(taste, pool, now);
    let len = pool.films.len();
    let mut picks = Vec::new();
    let mut strangers = Vec::new();
    for (order, film) in pool.films.iter().enumerate() {
        let note = taste.note_of(&film.id);
        if film.kind == "series" || known(note) || !rules.allow(film) {
            continue;
        }
        let fit = taste_match(film, profile);
        let score = fit + appeal(film, order, len) - fatigue(note);
        match fit > 0. {
            true => picks.push((score, film.clone())),
            false => strangers.push(film),
        }
    }
    add_luck(&mut picks, seed);
    let mut films = diversified(picks.clone(), ROW_MOST);
    for (place, film) in EXPLORE_AT.iter().zip(to_explore(strangers, seed)) {
        if *place <= films.len() {
            films.insert(*place, film);
        }
    }
    // Pentru pagina rândului: restul potrivirilor, cele mai bune întâi. Doar
    // primele se aleg variat; pentru o sută, `diversified` ar costa prea mult.
    picks.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, film) in picks {
        if films.len() == ROW_ALL {
            break;
        }
        if !films.iter().any(|chosen| chosen.id == film.id) {
            films.push(film);
        }
    }
    films.iter().map(film_card).collect()
}

/// Filmele bine cotate care n-au nimic din gusturile știute, altele la fiecare pornire.
fn to_explore(strangers: Vec<&Film>, seed: u64) -> Vec<Film> {
    let mut good: Vec<&Film> = Vec::new();
    for film in strangers {
        if film.rating.is_some_and(|rating| rating >= 7.) {
            good.push(film);
        }
    }
    good.sort_by(|a, b| jitter(seed, &b.id).total_cmp(&jitter(seed, &a.id)));
    good.into_iter().take(EXPLORE_AT.len()).cloned().collect()
}
