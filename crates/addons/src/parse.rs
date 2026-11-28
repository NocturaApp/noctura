//! Răspunsurile add-on-urilor, din text. Listele se citesc element cu element: un
//! titlu sau o sursă cu un câmp ciudat se sare, nu strică tot răspunsul. Fără
//! rețea, ca să poată fi testate cu fișiere mici (`tests/fixtures`).

use anyhow::{Result, bail};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::manifest::Manifest;
use crate::meta::{Meta, Preview};
use crate::stream::Stream;
use crate::subtitles::Subtitle;

pub fn parse_manifest(body: &str) -> Result<Manifest> {
    let Ok(manifest) = serde_json::from_str::<Manifest>(body) else {
        bail!("răspunsul nu e un manifest de add-on (JSON greșit)");
    };
    if manifest.id.is_empty() || manifest.name.is_empty() {
        bail!("manifestul nu are `id` sau `name`");
    }
    if manifest.resources.is_empty() {
        bail!("manifestul nu spune ce știe add-on-ul (`resources` e gol)");
    }
    Ok(manifest)
}

/// `{"metas": [...]}`
pub fn parse_catalog(body: &str) -> Result<Vec<Preview>> {
    list_in(body, "metas")
}

/// `{"streams": [...]}`
pub fn parse_streams(body: &str) -> Result<Vec<Stream>> {
    list_in(body, "streams")
}

/// `{"subtitles": [...]}`
pub fn parse_subtitles(body: &str) -> Result<Vec<Subtitle>> {
    list_in(body, "subtitles")
}

/// `{"meta": {...}}`; `null` înseamnă că add-on-ul nu știe titlul.
pub fn parse_meta(body: &str) -> Result<Meta> {
    let root = json(body)?;
    let Some(meta) = root.get("meta") else {
        bail!("răspunsul nu are `meta`");
    };
    if meta.is_null() {
        bail!("add-on-ul nu știe acest titlu");
    }
    match serde_json::from_value::<Meta>(meta.clone()) {
        Ok(meta) => Ok(meta),
        Err(error) => bail!("detaliile titlului nu se pot citi: {error}"),
    }
}

/// `DeserializeOwned`: aceeași citire pentru titluri, surse și subtitrări.
fn list_in<T: DeserializeOwned>(body: &str, field: &str) -> Result<Vec<T>> {
    let root = json(body)?;
    let Some(Value::Array(items)) = root.get(field) else {
        bail!("răspunsul nu are lista `{field}`");
    };
    let mut found = Vec::new();
    for item in items {
        if let Ok(item) = serde_json::from_value::<T>(item.clone()) {
            found.push(item);
        }
    }
    Ok(found)
}

fn json(body: &str) -> Result<Value> {
    match serde_json::from_str::<Value>(body) {
        Ok(root) => Ok(root),
        Err(_) => bail!("răspunsul nu e JSON valid"),
    }
}
