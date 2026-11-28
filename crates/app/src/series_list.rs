//! Ce carduri are ecranul Seriale: întâi serialele începute (din „Continuă
//! vizionarea”, cu episodul la care ai rămas), apoi serialele din „Lista mea”,
//! apoi serialele de cinema din domeniul public alese de noi. Fiecare o singură dată.

use gpui::SharedString;

use crate::catalog::{Card, Item, Origin};
use crate::demo_torrents::demo_item;
use crate::lang::tr;
use crate::swell::Swell;

/// Serialele noastre de pe archive.org, cu toate capitolele într-un torrent.
const OURS: [&str; 2] = ["Flash Gordon", "Flash Gordon's Trip to Mars"];

pub fn series_cards(swell: &Swell) -> Vec<Card> {
    let mut cards: Vec<Card> = Vec::new();
    for shelf in &swell.shelves {
        for card in &shelf.cards {
            if card.watched.is_some() && card.item.episode.is_some() {
                add(&mut cards, card.clone());
            }
        }
    }
    for item in &swell.my_list {
        if let Origin::Addon { kind } = &item.origin
            && kind.as_ref() == "series"
        {
            add(&mut cards, fresh(item.clone(), tr("Serial")));
        }
    }
    for name in OURS {
        if let Some(mut item) = demo_item(name) {
            // Serialul începe de la primul capitol, nu de la cel ales pentru Acasă.
            item.file = None;
            add(&mut cards, fresh(item, tr("Serial de cinema")));
        }
    }
    cards
}

fn fresh(item: Item, info: &str) -> Card {
    Card {
        item,
        info: SharedString::from(info.to_string()),
        watched: None,
        out_of_cache: false,
    }
}

fn add(cards: &mut Vec<Card>, card: Card) {
    if !cards.iter().any(|known| known.item.id == card.item.id) {
        cards.push(card);
    }
}
