//! Filmele din cataloagele add-on-urilor instalate, pentru ecranul Filme: prima
//! pagină din fiecare catalog de filme care se poate răsfoi fără căutare. Genurile
//! Stremio ale fiecărui film se traduc în genurile noastre (`movie_genres.rs`).
//! Cinemeta intră doar când e pornit și un add-on de stream-uri (`browse_list`).

use swell_addons::{Addon, Preview};

use crate::movie_genres::{GenreDef, genres_of};
use crate::movies_disk::AddonMovie;

/// Destule cât să umple câteva rânduri ale grilei, fără să acopere archive.org.
const MOST: usize = 80;

/// `None` când niciun catalog n-a răspuns: atunci rămân filmele de data trecută.
pub async fn browse_addons(
    http: reqwest::Client,
    addons: Vec<Addon>,
    defs: Vec<GenreDef>,
) -> Option<Vec<AddonMovie>> {
    let mut movies: Vec<AddonMovie> = Vec::new();
    let mut asked = 0;
    let mut answered = 0;
    for addon in &addons {
        for catalog in addon.manifest.browse_catalogs("movie") {
            asked += 1;
            match addon.catalog(&http, &catalog, &[]).await {
                Ok(previews) => {
                    answered += 1;
                    add_previews(&mut movies, &previews, &defs);
                }
                Err(error) => eprintln!("swell: {}: {error:#}", addon.manifest.name),
            }
        }
    }
    match asked > 0 && answered == 0 {
        true => None,
        false => Some(movies),
    }
}

fn add_previews(movies: &mut Vec<AddonMovie>, previews: &[Preview], defs: &[GenreDef]) {
    for preview in previews {
        let seen = movies.iter().any(|movie| movie.id == preview.id);
        if seen || preview.id.is_empty() || preview.kind != "movie" || movies.len() >= MOST {
            continue;
        }
        movies.push(AddonMovie {
            id: preview.id.clone(),
            title: preview.name.clone(),
            year: preview.year(),
            poster: preview.poster.clone(),
            genres: genres_of(&preview.genre_list(), defs),
        });
    }
}
