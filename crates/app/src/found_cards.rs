//! Rezultatele căutării (și ale rândurilor de pe Acasă) ca carduri. Imaginea,
//! metadatele și torrentul se află după identificatorul Internet Archive, deci un
//! rezultat fără el (de exemplu doar cu magnet, de la altă sursă) nu se poate încă
//! deschide și se sare.

use gpui::SharedString;
use noctura_indexers::SearchResult;

use crate::archive::SOURCE;
use crate::archive_picks::item;
use crate::archive_title::tidy;
use crate::catalog::Card;

/// Câte carduri arătăm dintr-o căutare; restul paginii nu mai încape pe ecran.
const MOST: usize = 48;

pub fn cards_of(results: &[SearchResult]) -> Vec<Card> {
    let mut cards: Vec<Card> = Vec::new();
    for result in results {
        let Some(id) = &result.id else {
            continue;
        };
        // Același titlu poate veni de două ori (de la două pagini sau surse).
        let seen = cards
            .iter()
            .any(|card| card.item.id.as_ref() == id.as_str());
        if result.source != SOURCE || seen || cards.len() >= MOST {
            continue;
        }
        cards.push(card_of(id, &result.title, result.year));
    }
    cards
}

pub fn card_of(id: &str, title: &str, year: Option<u32>) -> Card {
    let (title, year) = tidy(title, year);
    let info = match year {
        Some(year) => SharedString::from(year.to_string()),
        None => SharedString::default(),
    };
    Card {
        item: item(id, &title),
        info,
        watched: None,
        out_of_cache: false,
        rating: None,
    }
}
