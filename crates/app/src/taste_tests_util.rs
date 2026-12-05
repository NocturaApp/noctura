//! Filme și note de probă pentru testele motorului de recomandări. Cele mai
//! multe vin din `noctura_core::taste_samples`, comune cu testele de acolo.

pub use noctura_core::taste_samples::{DAY, NOW, archive, film, movie, pool_of, ready, watched};

pub fn ids(cards: &[crate::catalog::Card]) -> Vec<String> {
    cards.iter().map(|card| card.item.id.to_string()).collect()
}
