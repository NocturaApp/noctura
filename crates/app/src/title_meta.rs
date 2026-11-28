//! Ce arată fereastra de detalii și imaginea mare despre un titlu, oricare ar fi
//! sursa: archive.org dă fișierul video și licența, Cinemeta (sau alt add-on Stremio)
//! dă posterul, fundalul, genurile, distribuția și episoadele. Se ține și pe disc
//! (`web_meta.rs`); câmpurile noi au `serde(default)`, ca fișierele vechi să meargă.

use serde::{Deserialize, Serialize};

use crate::archive_video::VideoFile;
use crate::genre_names::genre_title;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Meta {
    pub title: String,
    pub year: Option<u32>,
    /// Descrierea, fără etichete HTML; poate fi goală.
    pub about: String,
    pub minutes: Option<u32>,
    pub license: Option<License>,
    pub creator: Option<String>,
    /// Fișierul pe care îl alege și motorul de torrent: cel mai mare video.
    pub video: Option<VideoFile>,
    #[serde(default)]
    pub genres: Vec<String>,
    #[serde(default)]
    pub cast: Vec<String>,
    #[serde(default)]
    pub directors: Vec<String>,
    /// Adresele pozelor, de la Cinemeta; se descarcă în `thumbs/`.
    #[serde(default)]
    pub poster: Option<String>,
    #[serde(default)]
    pub background: Option<String>,
    /// Id-ul Stremio (de obicei IMDb, `tt…`), pentru sursele din add-on-uri.
    #[serde(default)]
    pub stremio_id: Option<String>,
    /// `movie` sau `series`, cum le cer add-on-urile.
    #[serde(default)]
    pub stremio_kind: Option<String>,
    #[serde(default)]
    pub episodes: Vec<Episode>,
    /// Nota IMDb, de la Cinemeta.
    #[serde(default)]
    pub rating: Option<f32>,
    /// Numele sursei informațiilor din afara archive.org („Cinemeta”).
    #[serde(default)]
    pub credit: Option<String>,
    /// Titlul în limba aplicației, de la TMDB (`tmdb_local.rs`); nu se ține pe disc
    /// cu restul, pentru că depinde de limbă.
    #[serde(default, skip_serializing)]
    pub local_title: Option<String>,
}

/// Licența titlului: domeniul public se traduce la desenare, restul e un nume scurt.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum License {
    PublicDomain,
    Named(String),
}

/// Un episod de serial; `id` e cel cerut add-on-urilor (`tt…:sezon:episod`), gol
/// la un capitol de pe archive.org pe care Cinemeta nu-l știe.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Episode {
    pub id: String,
    pub season: u32,
    pub number: u32,
    pub title: String,
    /// Fișierul capitolului din torrentul archive.org; `None` la episoadele din add-on-uri.
    #[serde(default)]
    pub file: Option<String>,
    #[serde(default)]
    pub minutes: Option<u32>,
    /// Imaginea mică a episodului, de la Cinemeta.
    #[serde(default)]
    pub thumbnail: Option<String>,
}

impl Meta {
    /// „2010 · 15 min”; nota IMDb se desenează separat (`rating_badge.rs`), din ce se știe; gol dacă nu se știe nimic.
    pub fn line(&self) -> String {
        let mut parts = Vec::new();
        if let Some(year) = self.year {
            parts.push(year.to_string());
        }
        if let Some(minutes) = self.minutes {
            parts.push(format!("{minutes} min"));
        }
        if !self.genres.is_empty() {
            parts.push(genre_names(&self.genres));
        }
        parts.join(" · ")
    }
}

/// Titlul de arătat: cel tradus de TMDB, altfel `name`, cel de pe card.
pub fn shown_title(meta: Option<&Meta>, name: &str) -> String {
    match meta.and_then(|meta| meta.local_title.clone()) {
        Some(title) => title,
        None => name.to_string(),
    }
}

/// Genurile Cinemeta („Sci-Fi”) în limba aplicației; cele necunoscute rămân cum sunt.
fn genre_names(genres: &[String]) -> String {
    let mut names = Vec::new();
    for genre in genres {
        names.push(genre_title(genre).current());
    }
    names.join(", ")
}
