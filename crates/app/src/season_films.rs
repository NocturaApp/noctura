//! Filmele sărbătorii de acum (`noctura_core::season`), aduse de la Cinemeta ca să
//! aibă afiș, genuri și notă ca orice alt card. Detaliile stau pe disc
//! (`stremio_cache.rs`), deci doar prima dată se cer. Totul în paralel; un film
//! care nu răspunde lipsește doar el.

use futures::future::join_all;
use jiff::ZonedDateTime;
use noctura_core::season::{Season, season_on};

use crate::film::Film;
use crate::stremio_cache::load_stremio;
use crate::studio_films::film_from_meta;

/// Sărbătoarea și filmele ei, ținute împreună: după ce trece, rândul dispare.
pub struct SeasonFilms {
    pub season: Season,
    pub films: Vec<Film>,
}

/// Sărbătoarea de azi, după ceasul și fusul orar al calculatorului.
pub fn season_now() -> Option<Season> {
    let today = ZonedDateTime::now();
    season_on(today.month() as u32, today.day() as u32)
}

pub async fn fetch_season_films(http: reqwest::Client, season: Season) -> SeasonFilms {
    let mut waiting = Vec::new();
    for id in season.films() {
        waiting.push(fetch_one(&http, id));
    }
    let mut films = Vec::new();
    for film in join_all(waiting).await.into_iter().flatten() {
        films.push(film);
    }
    SeasonFilms { season, films }
}

async fn fetch_one(http: &reqwest::Client, id: &str) -> Option<Film> {
    match load_stremio(http, &crate::cinemeta::addon(), "movie", id).await {
        Ok(meta) => Some(film_from_meta(id, &meta)),
        Err(error) => {
            eprintln!("noctura: filmul de sărbători {id} lipsește: {error:#}");
            None
        }
    }
}
