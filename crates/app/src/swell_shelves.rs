//! Rândurile de pe Acasă, refăcute din ce știe aplicația: „Continuă vizionarea”
//! din istoric, recomandările și cele populare din add-on-uri (`home_addons.rs`),
//! rândurile pe genuri (`home_mix.rs`), apoi cele din `rows.json` (`home_archive.rs`) cu ultimele titluri găsite. Se refac
//! după fiecare film, la sosirea unui rând și la schimbarea limbii (numele
//! rândurilor sunt deja traduse). Tot aici: „Mai multe ca acesta” din detalii.

use std::collections::HashSet;

use gpui::Context;

use crate::catalog::Card;
use crate::history::watched;
use crate::history_shelf::continue_shelf;
use crate::home_addons::addon_shelves;
use crate::home_archive::archive_shelves;
use crate::home_mix::genre_shelves;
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
        shelves.extend(addon_shelves(
            &self.movies,
            &self.series,
            &self.taste.seen,
            self.home_seed,
        ));
        let mut taken = HashSet::new();
        for shelf in &shelves {
            for card in &shelf.cards {
                taken.insert(card.item.id.to_string());
            }
        }
        let seed = self.home_seed;
        shelves.extend(genre_shelves(&self.movies, seed, &mut taken));
        let addons = !self.movies.found.addons.is_empty();
        shelves.extend(archive_shelves(&self.home, seed, addons, &taken));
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
