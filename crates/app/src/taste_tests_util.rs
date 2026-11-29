//! Filme și note de probă pentru testele motorului de recomandări.

use crate::film::Film;
use crate::film_pool::Pool;
use crate::taste::{Note, Taste};

pub const NOW: u64 = 1_800_000_000;
pub const DAY: u64 = 86_400;

pub fn film(id: &str, genres: &[&str], directors: &[&str]) -> Film {
    Film {
        id: id.to_string(),
        kind: "movie".to_string(),
        title: id.to_string(),
        genres: genres.iter().map(|genre| genre.to_string()).collect(),
        directors: directors.iter().map(|name| name.to_string()).collect(),
        ..Film::default()
    }
}

/// Cu afiș și notă, ca să treacă de `recommend_rules.rs` când se testează scorul.
pub fn ready(mut film: Film) -> Film {
    film.poster = Some("poster.jpg".to_string());
    film.rating = Some(7.);
    film
}

pub fn pool_of(films: Vec<Film>) -> Pool {
    let mut pool = Pool::default();
    for film in films {
        pool.add(film);
    }
    pool
}

/// Un film pornit și văzut până la `reached` (0…1), acum.
pub fn watched(taste: &mut Taste, id: &str, reached: f64) {
    taste.films.push(Note {
        id: id.to_string(),
        last: NOW,
        plays: 1,
        reached,
        seconds: reached * 6000.,
        ..Note::default()
    });
}

pub fn ids(cards: &[crate::catalog::Card]) -> Vec<String> {
    cards.iter().map(|card| card.item.id.to_string()).collect()
}
