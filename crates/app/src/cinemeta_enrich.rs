//! Metadatele de la Cinemeta peste cele de la archive.org, pentru un titlu găsit
//! după nume și an (`cinemeta_match.rs`): în căutarea Cinemeta sau, dacă acolo
//! lipsește (scurtmetrajele), în sugestiile IMDb (`imdb_find.rs`). Potrivirea găsită, sau faptul că nu e
//! niciuna, se ține pe disc, ca o căutare să nu se repete la fiecare deschidere.
//! O eroare de rețea nu se ține minte: data viitoare încercăm din nou.

use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::cinemeta::{NAME, addon, search_catalog};
use crate::cinemeta_match::{names_with_others, pick, plain_title, title_key, year_in};
use crate::disk_json::{meta_file, read_json, write_json};
use crate::imdb_find::imdb_search;
use crate::stremio_cache::load_stremio;
use crate::stremio_meta::enrich;
use crate::title_meta::Meta;

/// Titlul din Cinemeta care se potrivește: tipul și id-ul IMDb.
#[derive(Clone, Serialize, Deserialize)]
struct Match {
    kind: String,
    id: String,
}

/// `name` e numele de pe card; uneori e mai curat decât titlul de la archive.org.
pub async fn add_cinemeta(http: &reqwest::Client, meta: &mut Meta, name: &str) {
    let year = meta.year.or(year_in(&meta.title));
    let names = names_with_others(&[name, &meta.title]);
    let found = match cached_find(http, &names, year).await {
        Ok(Some(found)) => found,
        Ok(None) => return,
        Err(error) => {
            eprintln!("noctura: Cinemeta nu răspunde pentru „{name}”: {error:#}");
            return;
        }
    };
    match load_stremio(http, &addon(), &found.kind, &found.id).await {
        Ok(full) => enrich(meta, &full, NAME),
        Err(error) => eprintln!(
            "noctura: Cinemeta n-a dat detaliile {}: {error:#}",
            found.id
        ),
    }
}

async fn cached_find(
    http: &reqwest::Client,
    names: &[String],
    year: Option<u32>,
) -> Result<Option<Match>> {
    let year_text = match year {
        Some(year) => year.to_string(),
        None => "fara-an".to_string(),
    };
    // „v2” a venit cu căutarea IMDb: un „nu e” de dinainte poate fi acum găsit.
    let path = meta_file(&["cinemeta-find", &title_key(&names[0]), &year_text, "v2"]);
    if let Some(known) = read_json::<Option<Match>>(&path) {
        return Ok(known);
    }
    let found = find(http, names, year).await?;
    if let Err(error) = write_json(&path, &found) {
        eprintln!("noctura: nu pot salva potrivirea Cinemeta: {error:#}");
    }
    Ok(found)
}

/// Întâi printre filme, apoi printre seriale (serialele vechi de cinema).
async fn find(
    http: &reqwest::Client,
    names: &[String],
    year: Option<u32>,
) -> Result<Option<Match>> {
    let cinemeta = addon();
    let query = plain_title(&names[0]);
    for kind in ["movie", "series"] {
        let found = cinemeta.search(http, &search_catalog(kind), query).await?;
        if let Some(preview) = pick(&found, names, year) {
            return Ok(Some(Match {
                kind: kind.to_string(),
                id: preview.id,
            }));
        }
    }
    let found = imdb_search(http, query).await?;
    let picked = pick(&found, names, year);
    Ok(picked.map(|preview| Match {
        kind: preview.kind,
        id: preview.id,
    }))
}
