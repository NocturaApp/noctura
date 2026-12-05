//! TMDB (themoviedb.org): titlul și descrierea unui film sau serial în limba
//! aplicației, după id-ul IMDb. Cinemeta le dă doar în engleză. Cheia e a
//! proiectului și poate doar citi; ce facem când TMDB o refuză e în `tmdb_local.rs`.

use std::time::Duration;

use anyhow::Result;
use serde::{Deserialize, Serialize};

pub const KEY: &str = "eyJhbGciOiJIUzI1NiJ9.eyJhdWQiOiI2MmY3YzNkNGNiMWJlZTllNDUxYTA0NTA3MjM2OTBiYSIsIm5iZiI6MTc5NTg3NTcwNS40NDcsInN1YiI6IjZiMGFlMzc5OGI5ODhiZGUyNTYxNWUwNiIsInNjb3BlcyI6WyJhcGlfcmVhZCJdLCJ2ZXJzaW9uIjoxfQ.H6O76mn77iL2yCD6Zo71XPZdNMHBz3LmsZCcLHnbnnQ";

/// Fereastra de detalii așteaptă după TMDB, deci nu-l lăsăm să o țină mult.
const WAIT: Duration = Duration::from_secs(6);

/// Titlul și descrierea într-o limbă; un câmp gol înseamnă că TMDB nu le are.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Local {
    pub title: String,
    pub about: String,
}

pub enum Answer {
    Text(Local),
    /// Cheia nu mai e primită (401): a expirat sau a fost retrasă.
    KeyRefused,
}

/// Filmele au `title`, serialele `name`.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Found {
    movie_results: Vec<Entry>,
    tv_results: Vec<Entry>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Entry {
    title: String,
    name: String,
    overview: String,
}

/// `language` e ca la TMDB: „ro-RO”, „pt-BR”.
pub async fn find_local(http: &reqwest::Client, imdb: &str, language: &str) -> Result<Answer> {
    let url = format!(
        "https://api.themoviedb.org/3/find/{imdb}?external_source=imdb_id&language={language}"
    );
    let response = http.get(url).bearer_auth(KEY).timeout(WAIT).send().await?;
    if response.status() == reqwest::StatusCode::UNAUTHORIZED {
        return Ok(Answer::KeyRefused);
    }
    let found: Found = response.error_for_status()?.json().await?;
    Ok(Answer::Text(local_of(found)))
}

fn local_of(found: Found) -> Local {
    let first = found
        .movie_results
        .into_iter()
        .chain(found.tv_results)
        .next();
    let Some(entry) = first else {
        return Local::default();
    };
    let title = match entry.title.is_empty() {
        true => entry.name,
        false => entry.title,
    };
    Local {
        title,
        about: entry.overview,
    }
}
