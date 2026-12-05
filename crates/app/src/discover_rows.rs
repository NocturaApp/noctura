//! Categoriile aduse de la Cinemeta (`noctura_discover.rs`) ca rânduri pe Acasă.
//! În fiecare rând titlurile sunt în ordinea omului: întâi ce i se potrivește,
//! cu puțin noroc, fără cele pornite deja. Greutatea rândului (`home_order.rs`)
//! vine din felul lui și din cât îi place omului genul.

use crate::discover_fetch::FoundRow;
use crate::discover_plan::Shape;
use crate::film::film_card;
use crate::home_order::Row;
use crate::profile::Profile;
use crate::taste::Taste;

use noctura_core::personal::{genre_fit, personal_order};

pub fn discover_rows(found: &[FoundRow], profile: &Profile, taste: &Taste, seed: u64) -> Vec<Row> {
    let mut rows = Vec::new();
    for row in found {
        let fit = genre_fit(profile, &row.ask.genre);
        let weight = match row.ask.shape {
            Shape::Genre => 0.3 + fit,
            Shape::Best => 0.5 + fit,
            Shape::New => 0.7,
            Shape::Series => 0.2 + fit,
        };
        let shelf = crate::catalog::Shelf::new(
            row.ask.title.current().to_string(),
            personal_order(&row.films, profile, taste, seed)
                .iter()
                .map(film_card)
                .collect(),
        );
        rows.push(Row { shelf, weight });
    }
    rows
}
