//! Ce carduri are ecranul Seriale: întâi serialele începute (din „Continuă
//! vizionarea”, cu episodul la care ai rămas), apoi serialele din „Lista mea”,
//! apoi cele populare din add-on-uri (`series_addons.rs`), apoi serialele de
//! cinema din domeniul public alese de noi. Fiecare o singură dată.

use std::collections::HashSet;

use gpui::SharedString;

use crate::archive_picks::{FLASH_GORDON, TRIP_TO_MARS, item};
use crate::catalog::{Card, Item, Origin};
use crate::home_mix::rotated;
use crate::lang::tr;
use crate::noctura::Noctura;

/// Serialele noastre de pe archive.org, cu toate capitolele într-un torrent.
const OURS: [(&str, &str); 2] = [
    (FLASH_GORDON, "Flash Gordon"),
    (TRIP_TO_MARS, "Flash Gordon's Trip to Mars"),
];

pub fn series_cards(noctura: &Noctura) -> Vec<Card> {
    let mut cards: Vec<Card> = Vec::new();
    for shelf in &noctura.shelves {
        for card in &shelf.cards {
            if card.watched.is_some() && card.item.episode.is_some() {
                add(&mut cards, card.clone());
            }
        }
    }
    for item in &noctura.my_list {
        if let Origin::Addon { kind } = &item.origin
            && kind.as_ref() == "series"
        {
            add(&mut cards, fresh(item.clone(), tr("Serial")));
        }
    }
    // Altă ordine la fiecare pornire, ca ecranul să nu arate mereu la fel; cu
    // categoriile de la Cinemeta, și alte seriale (`grid_mix.rs`).
    let popular = match noctura.series.mix.is_empty() {
        true => rotated(noctura.series.popular.clone(), noctura.home_seed),
        false => noctura.series.mix.clone(),
    };
    for card in popular {
        add(&mut cards, card);
    }
    // Serialele noastre sunt de pe archive.org; oprit, nu apar.
    let ours = match noctura.archive_on() {
        true => OURS.as_slice(),
        false => &[],
    };
    for &(id, name) in ours {
        let mut serial = item(id, name);
        // Serialul începe de la primul capitol, nu de la cel ales în tabel.
        serial.file = None;
        add(&mut cards, fresh(serial, tr("Serial de cinema")));
    }
    // Paginile aduse la derulare vin la capăt, unde a ajuns omul.
    for card in &noctura.series.more {
        add(&mut cards, card.clone());
    }
    unique(cards)
}

fn fresh(item: Item, info: &str) -> Card {
    Card {
        item,
        info: SharedString::from(info.to_string()),
        watched: None,
        out_of_cache: false,
        rating: None,
    }
}

fn add(cards: &mut Vec<Card>, card: Card) {
    cards.push(card);
}

/// Fiecare serial o singură dată, primul găsit. Lista se face la fiecare cadru,
/// deci cu un set, nu căutând prin toată lista la fiecare card.
fn unique(cards: Vec<Card>) -> Vec<Card> {
    let mut seen = HashSet::new();
    let mut kept = Vec::new();
    for card in cards {
        if seen.insert(card.item.id.clone()) {
            kept.push(card);
        }
    }
    kept
}
