//! Rândul sărbătorii de acum („Filme de Crăciun”), sus pe Acasă. Filmele sunt în
//! ordinea omului (`personal_order`): ce i se potrivește întâi, fără cele văzute.
//! Merge și la un profil nou, fără gusturi: atunci decid popularitatea și nota.

use noctura_core::personal::personal_order;
use noctura_core::season::Season;

use crate::catalog::{Card, Shelf};
use crate::film::film_card;
use crate::profile::Profile;
use crate::season_films::SeasonFilms;
use crate::taste::Taste;

/// Goală dacă azi nu e sărbătoarea pentru care s-au adus filmele.
pub fn season_cards(
    found: &Option<SeasonFilms>,
    today: Option<Season>,
    profile: &Profile,
    taste: &Taste,
    seed: u64,
) -> Vec<Card> {
    let Some(found) = found else {
        return Vec::new();
    };
    if today != Some(found.season) {
        return Vec::new();
    }
    let films = personal_order(&found.films, profile, taste, seed);
    films.iter().map(film_card).collect()
}

/// Un film apare o singură dată pe Acasă: ce e deja în rândul sărbătorii pleacă
/// din „Recomandate pentru tine”.
pub fn without_shown(cards: &mut Vec<Card>, shelves: &[Shelf]) {
    for shelf in shelves {
        for shown in &shelf.cards {
            cards.retain(|card| card.item.id != shown.item.id);
        }
    }
}
