//! Studiourile unui film (companiile de producție), de la TMDB după id-ul IMDb:
//! Cinemeta nu le dă. Răspunsul se ține pe disc, câte unul pe film, chiar și o
//! listă goală (un serial sau un film necunoscut TMDB), ca să nu se mai ceară.
//! Fără rețea sau cu cheia refuzată nu se scrie nimic: data viitoare încercăm iar.

use serde::{Deserialize, Serialize};

use crate::disk_json::{meta_file, read_json, write_json};
use crate::tmdb_get::{Got, tmdb_get};

/// O companie de producție; `id` e cel cerut la `/discover/movie?with_companies=`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Studio {
    pub id: u64,
    pub name: String,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Details {
    production_companies: Vec<Studio>,
}

/// `None` doar când nu știm: TMDB n-a răspuns sau a refuzat cheia.
pub async fn cached_studios(http: &reqwest::Client, imdb: &str) -> Option<Vec<Studio>> {
    let path = meta_file(&["tmdb-studios", imdb]);
    if let Some(studios) = read_json::<Vec<Studio>>(&path) {
        return Some(studios);
    }
    let url = format!("https://api.themoviedb.org/3/movie/{imdb}");
    let studios = match tmdb_get(http, &url).await {
        Ok(Got::Found(body)) => studios_in(&body),
        Ok(Got::Missing) => Vec::new(),
        Ok(Got::KeyRefused) => return None,
        Err(error) => {
            eprintln!("noctura: TMDB nu dă studiourile pentru {imdb}: {error:#}");
            return None;
        }
    };
    if let Err(error) = write_json(&path, &studios) {
        eprintln!("noctura: nu pot salva studiourile pentru {imdb}: {error:#}");
    }
    Some(studios)
}

/// Un răspuns pe care nu-l înțelegem e ca unul fără studiouri.
pub fn studios_in(body: &str) -> Vec<Studio> {
    let details: Details = serde_json::from_str(body).unwrap_or_default();
    details.production_companies
}
