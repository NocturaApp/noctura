//! Rândurile din `indexers/home/rows.json` (Blender Studio, comedii clasice, film
//! noir…) pe Acasă. Fără add-on-uri sunt tot ce are aplicația, deci apar toate.
//! Cu add-on-uri, filmele lor sunt cele noi și importante: atunci din rândurile
//! acestea apar doar câteva, jos, și altele la fiecare pornire (`seed`).

use std::collections::HashSet;

use crate::catalog::Shelf;
use crate::found_cards::card_of;
use crate::home_mix::rotated;
use crate::noctura_home::HomeRow;

/// Câte rânduri de pe archive.org rămân când există și filme din add-on-uri.
const BESIDE_ADDONS: usize = 2;

pub fn archive_shelves(
    rows: &[HomeRow],
    seed: u64,
    addons: bool,
    taken: &HashSet<String>,
) -> Vec<Shelf> {
    let mut shelves = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let mut cards = Vec::new();
        for item in &row.items {
            if !taken.contains(&item.id) {
                cards.push(card_of(&item.id, &item.title, item.year));
            }
        }
        if cards.is_empty() {
            continue;
        }
        shelves.push(Shelf {
            name: row.def.title.current().to_string().into(),
            cards: rotated(cards, seed.wrapping_add(index as u64 * 3)),
        });
    }
    // Și ordinea rândurilor se schimbă, nu doar începutul fiecăruia.
    let turn = match shelves.len() {
        0 => 0,
        len => (seed % len as u64) as usize,
    };
    shelves.rotate_left(turn);
    if addons {
        shelves.truncate(BESIDE_ADDONS);
    }
    shelves
}
