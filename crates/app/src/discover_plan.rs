//! Ce categorii cerem de la Cinemeta la pornirea asta (și la fiecare clic pe
//! Acasă): câteva genuri preferate de om, câteva alese la întâmplare dintre
//! celelalte, ca să apară mereu și altceva, „Cele mai apreciate” din două genuri,
//! noutățile anului și câteva genuri de seriale. Cinemeta are pentru fiecare gen
//! un catalog cu cele populare (`top`) și unul cu cele mai bine cotate (`imdbRating`).

use crate::genre_names::{GENRES, genre_title};
use crate::home_rows::RowTitle;
use crate::jitter::jitter;
use crate::profile::Profile;

const MOVIE_ROWS: usize = 8;
/// Din rândurile de filme, cel mult atâtea sunt din genurile preferate.
const LIKED_ROWS: usize = 3;
const SERIES_ROWS: usize = 3;

/// Felul rândului; `home_order.rs` îi dă după el locul pe Acasă.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Genre,
    Best,
    New,
    Series,
}

#[derive(Clone)]
pub struct Ask {
    pub kind: &'static str,
    pub catalog: &'static str,
    pub genre: String,
    pub title: RowTitle,
    pub shape: Shape,
}

pub fn plan(profile: &Profile, seed: u64, year: u32) -> Vec<Ask> {
    let mut asks = Vec::new();
    let (liked, others) = split(profile, seed, "movie");
    let mut movies: Vec<&str> = liked.iter().take(LIKED_ROWS).copied().collect();
    movies.extend(others.iter().take(MOVIE_ROWS - movies.len()));
    for genre in movies {
        asks.push(ask("movie", "top", genre, genre_title(genre), Shape::Genre));
    }
    let best = [liked.first().or(others.first()), others.last()];
    for genre in best.into_iter().flatten() {
        let name = genre_title(genre);
        let title = RowTitle {
            ro: format!("Cele mai apreciate: {}", name.ro),
            en: format!("Top rated: {}", name.en),
        };
        asks.push(ask("movie", "imdbRating", genre, title, Shape::Best));
    }
    let title = RowTitle {
        ro: format!("Noutăți {year}"),
        en: format!("New in {year}"),
    };
    asks.push(ask("movie", "year", &year.to_string(), title, Shape::New));
    let (liked, others) = split(profile, seed, "series");
    for genre in liked.iter().take(1).chain(others.iter()).take(SERIES_ROWS) {
        let name = genre_title(genre);
        let title = RowTitle {
            ro: format!("Seriale: {}", name.ro),
            en: format!("{} series", name.en),
        };
        asks.push(ask("series", "top", genre, title, Shape::Series));
    }
    asks
}

/// Genurile care îi plac omului (cel mai plăcut primul) și celelalte, amestecate.
fn split(profile: &Profile, seed: u64, salt: &str) -> (Vec<&'static str>, Vec<&'static str>) {
    let mut liked: Vec<(f32, &'static str)> = Vec::new();
    let mut others: Vec<(f32, &'static str)> = Vec::new();
    for (genre, _, _) in GENRES {
        let like = profile.like(&format!("g:{}", genre.to_lowercase()));
        let luck = jitter(seed, &format!("{salt}{genre}"));
        match like > 0. {
            true => liked.push((like + luck, genre)),
            false => others.push((luck, genre)),
        }
    }
    liked.sort_by(|a, b| b.0.total_cmp(&a.0));
    others.sort_by(|a, b| b.0.total_cmp(&a.0));
    let names = |list: Vec<(f32, &'static str)>| list.into_iter().map(|(_, name)| name).collect();
    (names(liked), names(others))
}

pub fn ask(
    kind: &'static str,
    catalog: &'static str,
    genre: &str,
    title: RowTitle,
    shape: Shape,
) -> Ask {
    Ask {
        kind,
        catalog,
        genre: genre.to_string(),
        title,
        shape,
    }
}
