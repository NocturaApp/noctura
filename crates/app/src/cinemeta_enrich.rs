//! Metadatele de la Cinemeta peste cele de la archive.org, pentru un titlu găsit
//! după nume și an (`cinemeta_match.rs`). Potrivirea găsită, sau faptul că nu e
//! niciuna, se ține pe disc, ca o căutare să nu se repete la fiecare deschidere.
//! O eroare de rețea nu se ține minte: data viitoare încercăm din nou.

use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::cinemeta::{NAME, addon, search_catalog};
use crate::cinemeta_match::{pick, plain_title, title_key, year_in};
use crate::disk_json::{meta_file, read_json, write_json};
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
    let Some(year) = meta.year.or(year_in(&meta.title)) else {
        return;
    };
    let names = [name.to_string(), meta.title.clone()];
    let found = match cached_find(http, &names, year).await {
        Ok(Some(found)) => found,
        Ok(None) => return,
        Err(error) => {
            eprintln!("swell: Cinemeta nu răspunde pentru „{name}”: {error:#}");
            return;
        }
    };
    match load_stremio(http, &addon(), &found.kind, &found.id).await {
        Ok(full) => enrich(meta, &full, NAME),
        Err(error) => eprintln!("swell: Cinemeta n-a dat detaliile {}: {error:#}", found.id),
    }
}

async fn cached_find(http: &reqwest::Client, names: &[String], year: u32) -> Result<Option<Match>> {
    let path = meta_file(&["cinemeta-find", &title_key(&names[0]), &year.to_string()]);
    if let Some(known) = read_json::<Option<Match>>(&path) {
        return Ok(known);
    }
    let found = find(http, names, year).await?;
    if let Err(error) = write_json(&path, &found) {
        eprintln!("swell: nu pot salva potrivirea Cinemeta: {error:#}");
    }
    Ok(found)
}

/// Întâi printre filme, apoi printre seriale (serialele vechi de cinema).
async fn find(http: &reqwest::Client, names: &[String], year: u32) -> Result<Option<Match>> {
    let cinemeta = addon();
    for kind in ["movie", "series"] {
        let query = plain_title(&names[0]);
        let found = cinemeta.search(http, &search_catalog(kind), query).await?;
        if let Some(preview) = pick(&found, names, year) {
            return Ok(Some(Match {
                kind: kind.to_string(),
                id: preview.id,
            }));
        }
    }
    Ok(None)
}
