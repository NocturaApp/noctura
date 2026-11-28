//! Rândurile de pe Acasă, refăcute din ce știe aplicația: „Continuă vizionarea”
//! din istoric, filmele și serialele populare din add-on-uri (`home_addons.rs`),
//! apoi rândurile din `rows.json` cu ultimele titluri găsite. Se refac
//! după fiecare film, la sosirea unui rând și la schimbarea limbii (numele
//! rândurilor sunt deja traduse). Tot aici: „Mai multe ca acesta” din detalii.

use gpui::Context;

use crate::catalog::{Card, Shelf};
use crate::found_cards::card_of;
use crate::history::watched;
use crate::history_shelf::continue_shelf;
use crate::home_addons::addon_shelves;
use crate::swell::Swell;

/// Câte titluri arată „Mai multe ca acesta”: două rânduri de câte trei.
const RELATED_MOST: usize = 6;

impl Swell {
    pub fn refresh_shelves(&mut self) {
        let mut shelves = Vec::new();
        if let Some(library) = &self.library {
            if let Some(shelf) = continue_shelf(library) {
                shelves.push(shelf);
            }
            if let Some(featured) = &mut self.featured {
                featured.watched = watched(library, &featured.item.id);
            }
        }
        shelves.extend(addon_shelves(&self.movies, &self.series, &self.taste.seen));
        for row in &self.home {
            if row.items.is_empty() {
                continue;
            }
            let mut cards = Vec::new();
            for item in &row.items {
                cards.push(card_of(&item.id, &item.title, item.year));
            }
            let name = row.def.title.current().to_string();
            shelves.push(Shelf {
                name: name.into(),
                cards,
            });
        }
        self.shelves = shelves;
    }

    /// Miniaturile tuturor cardurilor de pe Acasă (cele gata pe disc se sar repede).
    pub fn fetch_shelf_thumbs(&self, cx: &mut Context<Self>) {
        let mut cards = Vec::new();
        for shelf in &self.shelves {
            cards.extend(shelf.cards.iter().cloned());
        }
        self.fetch_card_thumbs(&cards, cx);
    }

    /// Alte titluri din rândul sau din căutarea în care e titlul `id`.
    pub fn related(&self, id: &str) -> Vec<Card> {
        let mut groups = Vec::new();
        for shelf in &self.shelves {
            groups.push(&shelf.cards);
        }
        groups.push(&self.search.results);
        for cards in groups {
            if cards.iter().any(|card| card.item.id.as_ref() == id) {
                return others(cards, id);
            }
        }
        Vec::new()
    }
}

fn others(cards: &[Card], id: &str) -> Vec<Card> {
    let mut picked = Vec::new();
    for card in cards {
        if card.item.id.as_ref() == id || picked.len() >= RELATED_MOST {
            continue;
        }
        let mut card = card.clone();
        // „Mai multe ca acesta” nu arată progres: e o recomandare, nu istoric.
        card.watched = None;
        picked.push(card);
    }
    picked
}
