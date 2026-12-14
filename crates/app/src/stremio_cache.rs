//! Detaliile de la un add-on Stremio, ținute pe disc ca cele de la archive.org
//! (`web_meta.rs`): întâi din `metadata/`, altfel de la add-on. Un titlu vechi
//! aproape nu se mai schimbă, deci cache-ul nu expiră. „v2”: fișierele de dinainte de
//! trailere nu le au, așa că se cer din nou o dată.

use anyhow::Result;
use noctura_addons::{Addon, Meta};

use crate::disk_json::{meta_file, read_json, write_json};

pub async fn load_stremio(
    http: &reqwest::Client,
    addon: &Addon,
    kind: &str,
    id: &str,
) -> Result<Meta> {
    let path = meta_file(&["stremio", kind, id, "v2"]);
    if let Some(meta) = read_json::<Meta>(&path) {
        return Ok(meta);
    }
    let meta = addon.meta(http, kind, id).await?;
    if let Err(error) = write_json(&path, &meta) {
        eprintln!("noctura: nu pot salva detaliile pentru {id}: {error:#}");
    }
    Ok(meta)
}
