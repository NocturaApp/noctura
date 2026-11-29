//! Rândul „De la Marvel Studios”: unul dintre studiourile preferate (aceeași
//! limită ca la filmele aduse, `favorite_studios.rs`), dacă știm destule titluri
//! nepornite de la el. Se face ca rândurile „Cu X” (`people_rows.rs`); altul la
//! fiecare pornire, dintre primele câteva.

use crate::catalog::Shelf;
use crate::favorite_studios::LIKED_ENOUGH;
use crate::film_pool::Pool;
use crate::jitter::jitter;
use crate::people_rows::person_shelf;
use crate::profile::Profile;
use crate::taste::Taste;

const LOOKED_AT: usize = 3;

/// Cel mult un rând: două rânduri de la studiouri ar semăna prea mult.
pub fn studio_shelves(pool: &Pool, profile: &Profile, taste: &Taste, seed: u64) -> Vec<Shelf> {
    let mut studios: Vec<(f32, &str)> = Vec::new();
    for (key, like) in &profile.likes {
        if key.starts_with("p:") && *like >= LIKED_ENOUGH {
            studios.push((*like, key));
        }
    }
    studios.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(b.1)));
    studios.truncate(LOOKED_AT);
    studios.sort_by(|a, b| jitter(seed, b.1).total_cmp(&jitter(seed, a.1)));
    for (_, key) in studios {
        if let Some(shelf) = person_shelf(key, pool, taste) {
            return vec![shelf];
        }
    }
    Vec::new()
}
