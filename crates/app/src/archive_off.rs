//! Sursele „Internet Archive” (filme) și „Internet Archive (imagini)” (poze) se pot
//! opri din Setări. Oprite, nu doar că nu se mai caută în ele: nici ce au adus deja
//! (în memorie sau în cache, `movies.json`, `home-rows.json`) nu mai apare nicăieri.
//! Aici sunt numele lor și filtrele simple; ce face `Noctura` e în
//! `noctura_archive_off.rs`.

use crate::catalog::{Card, Item, Origin, Shelf};
use crate::movies_list::MoviesState;
use crate::prefs::Source;

/// Numele din `indexers/archive-org.json`; genurile Filme, rândurile de pe Acasă și
/// serialele noastre de cinema vin toate de acolo.
pub const ARCHIVE: &str = "Internet Archive";
/// Numele din `indexers/archive-org-images.json`, sursa albumelor de pe ecranul Poze.
pub const ARCHIVE_IMAGES: &str = "Internet Archive (imagini)";

/// O sursă e pornită dacă nu e în listă ca oprită; una necunoscută rămâne pornită,
/// ca o definiție redenumită să nu golească aplicația.
pub fn source_on(sources: &[Source], name: &str) -> bool {
    for source in sources {
        if source.name == name {
            return source.enabled;
        }
    }
    true
}

pub fn is_archive(item: &Item) -> bool {
    item.origin == Origin::Archive
}

pub fn drop_archive_cards(cards: &mut Vec<Card>) {
    cards.retain(|card| !is_archive(&card.item));
}

/// Genurile de pe archive.org sunt singura intrare a lui archive.org în grila Filme,
/// în rândurile pe genuri și în recomandări (`film_pool.rs`). Golite, la următoarea
/// salvare `movies.json` se scrie și el fără ele.
pub fn forget_archive_movies(movies: &mut MoviesState) {
    movies.found.archive.clear();
}

/// Și rândurile rămase fără niciun card pleacă, ca Acasă să nu arate rânduri goale.
pub fn drop_archive_shelves(shelves: &mut Vec<Shelf>) {
    for shelf in shelves.iter_mut() {
        drop_archive_cards(&mut shelf.cards);
    }
    shelves.retain(|shelf| !shelf.cards.is_empty());
}
