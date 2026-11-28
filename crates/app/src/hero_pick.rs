//! Ce titlu ajunge în imaginea mare de pe Acasă. Candidații sunt primele titluri
//! din fiecare rând, fără „Continuă vizionarea”, într-o ordine nouă la fiecare
//! pornire, ca la Netflix. Ajunge acolo primul care are o poză destul de mare:
//! fundalul de la Cinemeta sau poza noastră din `assets/art`. O miniatură de pe
//! archive.org, întinsă pe tot ecranul, ar arăta ca o pată.

use gpui::SharedString;

use crate::catalog::{Art, Item, Shelf};
use crate::title_meta::Meta;

/// Din fiecare rând încercăm doar primele câteva titluri; mai jos nu le vede nimeni.
const FROM_EACH_ROW: usize = 3;

/// Un titlu de încercat și eticheta de deasupra numelui (numele rândului lui).
pub struct HeroCandidate {
    pub item: Item,
    pub kicker: SharedString,
}

/// `shelves` începe cu „Continuă vizionarea”, dacă există (`refresh_shelves`).
/// Rândul acela e chiar sub imagine, deci titlurile lui nu intră. Lista pornește
/// din alt loc la fiecare pornire (`seed`), ca imaginea să fie alta de fiecare dată.
pub fn hero_candidates(shelves: &[Shelf], seed: u64) -> Vec<HeroCandidate> {
    let mut found: Vec<HeroCandidate> = Vec::new();
    for shelf in shelves {
        let started = shelf
            .cards
            .first()
            .is_some_and(|card| card.watched.is_some());
        if started {
            continue;
        }
        for card in shelf.cards.iter().take(FROM_EACH_ROW) {
            if found.iter().any(|known| known.item.id == card.item.id) {
                continue;
            }
            found.push(HeroCandidate {
                item: card.item.clone(),
                kicker: shelf.name.to_uppercase().into(),
            });
        }
    }
    if !found.is_empty() {
        let turn = (seed % found.len() as u64) as usize;
        found.rotate_left(turn);
    }
    found
}

/// Poza imaginii mari, dacă titlul are una destul de mare; altfel `None`.
pub fn hero_picture(item: &Item, meta: Option<&Meta>) -> Option<Art> {
    if let Some(background) = meta.and_then(|meta| meta.background.as_ref()) {
        return Some(Art::Poster(background.clone().into()));
    }
    match &item.art {
        Art::Asset(_) => Some(item.art.clone()),
        _ => None,
    }
}
