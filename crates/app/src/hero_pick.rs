//! Ce titlu ajunge în imaginea mare de pe Acasă. Candidații, în ordine: ultimul
//! titlu început și nevăzut până la capăt („Continuă vizionarea”), apoi primele
//! titluri din fiecare rând. Ajunge acolo primul care are o poză destul de mare:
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
pub fn hero_candidates(shelves: &[Shelf]) -> Vec<HeroCandidate> {
    let mut found: Vec<HeroCandidate> = Vec::new();
    for shelf in shelves {
        let started = shelf
            .cards
            .first()
            .is_some_and(|card| card.watched.is_some());
        // Din „Continuă vizionarea” contează doar ultimul titlu atins.
        let most = match started {
            true => 1,
            false => FROM_EACH_ROW,
        };
        for card in shelf.cards.iter().take(most) {
            if found.iter().any(|known| known.item.id == card.item.id) {
                continue;
            }
            found.push(HeroCandidate {
                item: card.item.clone(),
                kicker: shelf.name.to_uppercase().into(),
            });
        }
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
