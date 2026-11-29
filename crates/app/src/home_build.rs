//! Toate rândurile posibile de pe Acasă, fiecare cu greutatea lui, înainte să
//! fie ordonate (`home_order.rs`): cele populare, „Pentru că ai văzut X”, actorii
//! și regizorii preferați, categoriile de la Cinemeta, perioadele, genurile și
//! rândurile de pe archive.org. Greutățile spun cât de sus ar sta fără noroc.

use std::collections::HashSet;

use crate::because::because_shelves;
use crate::discover_rows::discover_rows;
use crate::era_rows::era_shelves;
use crate::film_pool::Pool;
use crate::home_addons::popular_rows;
use crate::home_archive::archive_shelves;
use crate::home_mix::genre_shelves;
use crate::home_order::Row;
use crate::noctura::Noctura;
use crate::people_rows::people_shelves;
use crate::profile::Profile;
use crate::studio_rows::studio_shelves;

pub fn home_rows(noctura: &Noctura, pool: &Pool, profile: &Profile, now: u64) -> Vec<Row> {
    let (seed, taste, movies) = (noctura.home_seed, &noctura.taste, &noctura.movies);
    let mut rows = popular_rows(movies, &noctura.series, seed);
    for shelf in because_shelves(pool, taste, seed, now) {
        rows.push(Row { shelf, weight: 1.3 });
    }
    for shelf in people_shelves(pool, profile, taste, seed) {
        rows.push(Row { shelf, weight: 1. });
    }
    for shelf in studio_shelves(pool, profile, taste, seed) {
        rows.push(Row { shelf, weight: 1. });
    }
    rows.extend(discover_rows(&movies.discover, profile, taste, seed));
    for (shelf, like) in era_shelves(pool, profile, taste, seed) {
        rows.push(Row {
            shelf,
            weight: 0.3 + like,
        });
    }
    // Fiecare rând își alege singur titlurile; cele repetate le scoate `ordered`.
    for shelf in genre_shelves(movies, seed, &mut HashSet::new()) {
        rows.push(Row { shelf, weight: 0.1 });
    }
    let addons = !movies.found.addons.is_empty();
    for shelf in archive_shelves(&noctura.home, seed, addons, &HashSet::new()) {
        rows.push(Row { shelf, weight: 0. });
    }
    rows
}
