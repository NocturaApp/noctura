//! Ce arată fereastra de detalii și imaginea mare despre un titlu, oricare ar fi
//! sursa: archive.org dă fișierul video și licența, Cinemeta (sau alt add-on Stremio)
//! dă posterul, fundalul, genurile, distribuția și episoadele. Se ține și pe disc
//! (`web_meta.rs`); câmpurile noi au `serde(default)`, ca fișierele vechi să meargă.

// Datele titlului sunt comune cu telefonul (`noctura-core`); aici rămân
// textele de pe ecran, cu genurile traduse.
pub use noctura_core::title_meta::{Episode, License, Meta};

use crate::genre_names::genre_title;

/// „2010 · 15 min”; nota IMDb se desenează separat (`rating_badge.rs`), din ce se știe; gol dacă nu se știe nimic.
pub fn meta_line(meta: &Meta) -> String {
    let mut parts = Vec::new();
    if let Some(year) = meta.year {
        parts.push(year.to_string());
    }
    if let Some(minutes) = meta.minutes {
        parts.push(format!("{minutes} min"));
    }
    if !meta.genres.is_empty() {
        parts.push(genre_names(&meta.genres));
    }
    parts.join(" · ")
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
