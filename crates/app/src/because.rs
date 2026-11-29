//! Rândurile „Pentru că ai văzut X”: pentru filmele care i-au plăcut omului cel
//! mai mult în ultima vreme, titlurile care seamănă cu ele. Asemănarea pune
//! greutate pe ce leagă cu adevărat două filme: același regizor, aceeași serie
//! (cuvinte din titlu), aceiași actori, apoi genurile și deceniul. Aceleași reguli
//! ca la „Recomandate pentru tine” (`recommend_rules.rs`): fără archive.org pentru
//! cine nu se uită la așa ceva, fără titluri fără notă sau mult prea vechi.

use crate::catalog::Shelf;
use crate::film::{Film, film_card};
use crate::film_keys::keys;
use crate::film_pool::Pool;
use crate::jitter::jitter;
use crate::lang::tr;
use crate::note_weight::note_weight;
use crate::profile::{HALF_LIFE, fade};
use crate::rank::known;
use crate::recommend_rules::{Rules, rules};
use crate::taste::Taste;

/// Cât trebuie să-i fi plăcut un film ca să aibă rândul lui (cam „văzut pe jumătate”).
const LIKED_ENOUGH: f32 = 1.5;
/// Dintre primele câteva preferate, la fiecare pornire altele două.
const ANCHORS_LOOKED_AT: usize = 4;
const ROWS: usize = 2;
/// Sub atât, filmul doar are un gen în comun.
const ALIKE_ENOUGH: f32 = 2.;
const ROW_LEAST: usize = 6;
const ROW_MOST: usize = 20;

pub fn because_shelves(pool: &Pool, taste: &Taste, seed: u64, now: u64) -> Vec<Shelf> {
    let mut anchors: Vec<(f32, &Film)> = Vec::new();
    for note in &taste.films {
        let weight = note_weight(note, now) * fade(now, note.last, HALF_LIFE);
        let film = taste.facts.get(&note.id).or(pool.get(&note.id));
        if let (true, Some(film)) = (weight >= LIKED_ENOUGH, film) {
            anchors.push((weight + jitter(seed, &note.id), film));
        }
    }
    anchors.sort_by(|a, b| b.0.total_cmp(&a.0));
    let rules = rules(taste, pool, now);
    let mut shelves = Vec::new();
    for (_, anchor) in anchors.into_iter().take(ANCHORS_LOOKED_AT) {
        let cards = alike(anchor, pool, taste, &rules, seed);
        if cards.len() >= ROW_LEAST && shelves.len() < ROWS {
            let name = tr("Pentru că ai văzut {}").replace("{}", &anchor.title);
            shelves.push(Shelf {
                name: name.into(),
                cards,
            });
        }
    }
    shelves
}

fn alike(
    anchor: &Film,
    pool: &Pool,
    taste: &Taste,
    rules: &Rules,
    seed: u64,
) -> Vec<crate::catalog::Card> {
    let traits = keys(anchor);
    let mut found: Vec<(f32, &Film)> = Vec::new();
    for film in &pool.films {
        let same_kind = (film.kind == "series") == (anchor.kind == "series");
        let skip = known(taste.note_of(&film.id)) || !rules.allow(film);
        if film.id == anchor.id || !same_kind || skip {
            continue;
        }
        let mut score = 0.;
        for key in keys(film) {
            if traits.contains(&key) {
                score += weight_of(&key);
            }
        }
        if score >= ALIKE_ENOUGH {
            found.push((score + 0.5 * jitter(seed, &film.id), film));
        }
    }
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    found
        .iter()
        .take(ROW_MOST)
        .map(|(_, film)| film_card(film))
        .collect()
}

fn weight_of(key: &str) -> f32 {
    match key.split_once(':').map(|(kind, _)| kind) {
        Some("d") => 3.,
        Some("w") => 2.5,
        Some("c") => 1.5,
        Some("g") => 1.,
        Some("y") => 0.5,
        _ => 0.,
    }
}
