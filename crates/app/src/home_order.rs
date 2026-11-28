//! Ordinea rândurilor de pe Acasă. Fiecare rând vine cu o greutate: cât îi place
//! omului ce e în el (genul, deceniul, oamenii) și cât de important e felul lui.
//! Peste greutate se pune puțin noroc (`jitter`), alt la fiecare pornire și la
//! fiecare clic pe Acasă: ce-i place omului stă mai sus, dar nu mereu la fel.
//! Apoi un titlu apare o singură dată pe Acasă (rândurile de mai jos îl pierd), iar
//! două rânduri cu același nume („Groază” de pe archive.org și de la Cinemeta) nu.

use std::collections::HashSet;

use crate::catalog::Shelf;
use crate::jitter::jitter;

/// Cât de mult poate muta norocul un rând față de greutatea lui.
const LUCK: f32 = 0.9;
/// Un rând cu mai puțin de atât pare gol.
const ROW_LEAST: usize = 6;
const ROW_MOST: usize = 20;
/// Ca la Netflix: destule cât să fie de unde alege, nu cât să nu se mai termine.
const ROWS_MOST: usize = 22;

pub struct Row {
    pub shelf: Shelf,
    pub weight: f32,
}

pub fn ordered(mut rows: Vec<Row>, seed: u64, taken: &mut HashSet<String>) -> Vec<Shelf> {
    for row in &mut rows {
        row.weight += LUCK * jitter(seed, &row.shelf.name);
    }
    rows.sort_by(|a, b| b.weight.total_cmp(&a.weight));
    let mut names: HashSet<String> = HashSet::new();
    let mut shelves = Vec::new();
    for row in rows {
        if shelves.len() == ROWS_MOST || names.contains(row.shelf.name.as_ref()) {
            continue;
        }
        let mut cards = Vec::new();
        for card in row.shelf.cards {
            if cards.len() < ROW_MOST && !taken.contains(card.item.id.as_ref()) {
                cards.push(card);
            }
        }
        if cards.len() < ROW_LEAST {
            continue;
        }
        for card in &cards {
            taken.insert(card.item.id.to_string());
        }
        names.insert(row.shelf.name.to_string());
        shelves.push(Shelf {
            name: row.shelf.name,
            cards,
        });
    }
    shelves
}
