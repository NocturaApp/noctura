//! Aducerea categoriilor alese de `discover_plan.rs` de la Cinemeta, toate odată:
//! câte o cerere pentru fiecare, în paralel, ca Acasă să le aibă într-o clipă.
//! O categorie care nu răspunde lipsește doar ea.

use futures::future::join_all;
use noctura_addons::resource_url;

use crate::discover_plan::Ask;
use crate::film::Film;
use crate::rich_catalog::parse_rich;

/// O categorie adusă: ce s-a cerut și titlurile ei, cele populare primele.
#[derive(Clone)]
pub struct FoundRow {
    pub ask: Ask,
    pub films: Vec<Film>,
}

pub async fn discover(http: reqwest::Client, asks: Vec<Ask>) -> Vec<FoundRow> {
    let base = crate::cinemeta::addon().base();
    let mut waiting = Vec::new();
    for ask in asks {
        waiting.push(fetch_row(&http, &base, ask));
    }
    let mut rows = Vec::new();
    for row in join_all(waiting).await {
        match row {
            Ok(row) if !row.films.is_empty() => rows.push(row),
            Ok(_) => {}
            Err(error) => eprintln!("noctura: o categorie de la Cinemeta lipsește: {error:#}"),
        }
    }
    rows
}

async fn fetch_row(http: &reqwest::Client, base: &str, ask: Ask) -> anyhow::Result<FoundRow> {
    // Un gen gol înseamnă tot catalogul (filmele populare de la configurare).
    let mut extra = Vec::new();
    if !ask.genre.is_empty() {
        extra.push(("genre".to_string(), ask.genre.clone()));
    }
    let url = resource_url(base, "catalog", ask.kind, ask.catalog, &extra);
    let body = http
        .get(&url)
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    let films = parse_rich(&body, ask.kind)?;
    Ok(FoundRow { ask, films })
}
