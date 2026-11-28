//! Metadatele unui titlu, pe runtime-ul din `web.rs`: întâi din cache-ul de pe disc,
//! altfel de la `archive.org/metadata/{id}`. Ce sosește se scrie în cache, ca
//! detaliile să apară imediat data viitoare și fără internet. Metadatele unui titlu
//! vechi aproape nu se mai schimbă, deci cache-ul nu expiră. Peste ele, dacă e
//! pornit, Cinemeta pune posterul, genurile și distribuția (`cinemeta_enrich.rs`).

use std::path::PathBuf;

use anyhow::Result;

use crate::archive::metadata_url;
use crate::archive_meta::parse;
use crate::cinemeta_enrich::add_cinemeta;
use crate::disk_json::{meta_file, read_json, write_json};
use crate::title_meta::Meta;

/// Ce cerem pentru un titlu de pe archive.org.
pub struct Ask {
    pub id: String,
    /// Bucata din numele fișierului video, ca la `Item::file`.
    pub hint: Option<String>,
    /// Numele de pe card, pentru potrivirea cu Cinemeta.
    pub name: String,
    pub cinemeta: bool,
}

pub async fn load_meta(http: reqwest::Client, ask: Ask) -> Result<Meta> {
    let mut meta = load_archive(&http, &ask.id, ask.hint.as_deref()).await?;
    if ask.cinemeta {
        add_cinemeta(&http, &mut meta, &ask.name).await;
    }
    Ok(meta)
}

async fn load_archive(http: &reqwest::Client, id: &str, hint: Option<&str>) -> Result<Meta> {
    let path = cache_file(id, hint);
    if let Some(meta) = read_json::<Meta>(&path) {
        return Ok(meta);
    }
    let body = http
        .get(metadata_url(id))
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    let meta = parse(&body, hint)?;
    if let Err(error) = write_json(&path, &meta) {
        eprintln!("noctura: nu pot salva metadatele pentru {id}: {error:#}");
    }
    Ok(meta)
}

/// Cu altă bucată de nume, alt fișier video: Flash Gordon are câte un capitol.
/// „v2” a venit odată cu capitolele (`archive_chapters.rs`), „v3” cu cadrele lor
/// (`archive_frames.rs`): fișierele mai vechi nu le au, deci se cer o dată din nou.
fn cache_file(id: &str, hint: Option<&str>) -> PathBuf {
    match hint {
        Some(hint) => meta_file(&[id, hint, "v3"]),
        None => meta_file(&[id, "v3"]),
    }
}
