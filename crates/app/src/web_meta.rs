//! Metadatele unui titlu, pe runtime-ul din `web.rs`: întâi din cache-ul de pe disc,
//! altfel de la `archive.org/metadata/{id}`. Ce sosește se scrie în cache, ca
//! detaliile să apară imediat data viitoare și fără internet. Metadatele unui titlu
//! vechi aproape nu se mai schimbă, deci cache-ul nu expiră.

use std::path::PathBuf;

use anyhow::Result;

use crate::archive::metadata_url;
use crate::archive_meta::{Meta, parse};
use crate::thumbs::safe_name;
use crate::web::data_path;

pub async fn load_meta(http: reqwest::Client, id: String, hint: Option<String>) -> Result<Meta> {
    let path = cache_file(&id, hint.as_deref());
    if let Ok(text) = std::fs::read_to_string(&path)
        && let Ok(meta) = serde_json::from_str::<Meta>(&text)
    {
        return Ok(meta);
    }
    let body = http
        .get(metadata_url(&id))
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    let meta = parse(&body, hint.as_deref())?;
    if let Err(error) = save(&path, &meta) {
        eprintln!("swell: nu pot salva metadatele pentru {id}: {error:#}");
    }
    Ok(meta)
}

/// Cu altă bucată de nume, alt fișier video: Flash Gordon are câte un capitol.
fn cache_file(id: &str, hint: Option<&str>) -> PathBuf {
    let name = match hint {
        Some(hint) => format!("{}~{}.json", safe_name(id), safe_name(hint)),
        None => format!("{}.json", safe_name(id)),
    };
    data_path("metadata").join(name)
}

fn save(path: &PathBuf, meta: &Meta) -> Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let part = path.with_extension("part");
    std::fs::write(&part, serde_json::to_string(meta)?)?;
    std::fs::rename(&part, path)?;
    Ok(())
}
