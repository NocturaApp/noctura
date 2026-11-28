//! Căutarea unui titlu în sugestiile IMDb, când căutarea Cinemeta nu-l găsește.
//! Cinemeta lasă afară scurtmetrajele (Sintel, Big Buck Bunny, Elephants Dream),
//! iar fără id-ul lor IMDb nu primeau nici detalii, nici subtitrări, deși
//! OpenSubtitles are zeci pentru ele. E aceeași căutare pe care o face caseta de
//! pe imdb.com; dacă nu răspunde, titlul rămâne doar cu datele de la archive.org.
//!
//! Rezultatele devin `Preview`, ca alegerea să fie aceeași ca la Cinemeta
//! (`cinemeta_match::pick`).

use anyhow::Result;
use noctura_addons::{Loose, Preview};
use reqwest::Url;
use serde::Deserialize;

#[derive(Deserialize)]
struct Answer {
    #[serde(default)]
    d: Vec<Suggestion>,
}

/// `l` e numele, `y` anul, `qid` felul („movie”, „short”, „tvSeries”…).
#[derive(Deserialize)]
struct Suggestion {
    id: String,
    #[serde(default)]
    l: String,
    y: Option<u32>,
    qid: Option<String>,
}

pub async fn imdb_search(http: &reqwest::Client, query: &str) -> Result<Vec<Preview>> {
    let query = query.trim().to_lowercase();
    let Some(first) = query.chars().next() else {
        return Ok(Vec::new());
    };
    let mut url = Url::parse("https://v2.sg.media-imdb.com/suggestion/")?;
    if let Ok(mut path) = url.path_segments_mut() {
        path.pop_if_empty();
        path.push(&first.to_string());
        path.push(&format!("{query}.json"));
    }
    let answer: Answer = http
        .get(url)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let mut found = Vec::new();
    for suggestion in answer.d {
        // Restul sunt oameni (`nm…`) sau liste, nu titluri.
        if suggestion.id.starts_with("tt") {
            found.push(preview_of(suggestion));
        }
    }
    Ok(found)
}

fn preview_of(suggestion: Suggestion) -> Preview {
    let kind = match suggestion.qid.as_deref() {
        Some("tvSeries") | Some("tvMiniSeries") => "series",
        _ => "movie",
    };
    Preview {
        id: suggestion.id,
        kind: kind.to_string(),
        name: suggestion.l,
        release_info: suggestion.y.map(|year| Loose::Text(year.to_string())),
        ..Preview::default()
    }
}
