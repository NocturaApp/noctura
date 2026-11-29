//! Filmele unui studio, de la TMDB: cele mai populare cu destule voturi
//! (`/discover/movie?with_companies=`), apoi id-ul IMDb al fiecăruia, ca să devină
//! carduri Cinemeta ca toate celelalte (`studio_films.rs`). Id-ul IMDb al unui
//! film nu se schimbă, deci se ține pe disc; lista studioului se cere la pornire.

use serde::Deserialize;

use crate::disk_json::{meta_file, read_json, write_json};
use crate::tmdb_get::{Got, tmdb_get};

/// Sub atâtea voturi sunt filme mici sau încă neieșite; nu le recomandăm.
const VOTES: u32 = 200;

#[derive(Default, Deserialize)]
#[serde(default)]
struct Page {
    results: Vec<Entry>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Entry {
    id: u64,
    imdb_id: Option<String>,
}

/// Id-urile TMDB ale primei pagini (douăzeci de filme), cele populare primele.
pub async fn company_films(http: &reqwest::Client, company: u64) -> Vec<u64> {
    let url = format!(
        "https://api.themoviedb.org/3/discover/movie?with_companies={company}\
         &sort_by=popularity.desc&vote_count.gte={VOTES}"
    );
    let Ok(Got::Found(body)) = tmdb_get(http, &url).await else {
        return Vec::new();
    };
    ids_in(&body)
}

pub fn ids_in(body: &str) -> Vec<u64> {
    let page: Page = serde_json::from_str(body).unwrap_or_default();
    let mut ids = Vec::new();
    for entry in page.results {
        ids.push(entry.id);
    }
    ids
}

pub async fn imdb_of(http: &reqwest::Client, tmdb: u64) -> Option<String> {
    let path = meta_file(&["tmdb-imdb", &tmdb.to_string()]);
    if let Some(imdb) = read_json::<String>(&path) {
        return Some(imdb);
    }
    let url = format!("https://api.themoviedb.org/3/movie/{tmdb}/external_ids");
    let Ok(Got::Found(body)) = tmdb_get(http, &url).await else {
        return None;
    };
    let entry: Entry = serde_json::from_str(&body).ok()?;
    let imdb = entry.imdb_id.filter(|imdb| imdb.starts_with("tt"))?;
    let _ = write_json(&path, &imdb);
    Some(imdb)
}
