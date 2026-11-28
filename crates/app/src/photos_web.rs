//! Albumele de poze pe runtime-ul din `web.rs`: căutarea lor în sursa de imagini și
//! metadatele fiecăruia, întâi din cache-ul de pe disc, altfel de la archive.org.
//! Un album vechi aproape nu se mai schimbă, deci cache-ul nu expiră, ca la filme.

use anyhow::{Result, anyhow};
use noctura_indexers::{Definition, Kind, Searcher, load_folder};

use crate::archive::metadata_url;
use crate::disk_json::{meta_file, read_json, write_json};
use crate::photos_albums::{AlbumRef, AlbumsFile, albums_query};
use crate::photos_meta::{AlbumMeta, parse_album};
use crate::web::indexers_folder;

/// Albumele găsite, în ordinea din `albums.json`, nu în cea dată de căutare.
pub async fn search_albums(searcher: Searcher, file: AlbumsFile) -> Result<Vec<AlbumRef>> {
    let source = photo_source(&file.source)?;
    let results = searcher.search(&source, &albums_query(&file), 1).await?;
    let mut albums = Vec::new();
    for id in &file.albums {
        for result in &results {
            if result.id.as_ref() == Some(id) {
                albums.push(AlbumRef {
                    id: id.clone(),
                    title: result.title.clone(),
                });
                break;
            }
        }
    }
    Ok(albums)
}

fn photo_source(id: &str) -> Result<Definition> {
    let (definitions, _) = load_folder(&indexers_folder())?;
    for definition in definitions {
        if definition.id == id && definition.kind.contains(&Kind::Photo) {
            return Ok(definition);
        }
    }
    Err(anyhow!("sursa de imagini „{id}” nu e în `indexers/`"))
}

pub async fn load_album(http: reqwest::Client, id: String) -> Result<AlbumMeta> {
    let path = meta_file(&[&id, "photos", "v1"]);
    if let Some(meta) = read_json::<AlbumMeta>(&path) {
        return Ok(meta);
    }
    let body = http
        .get(metadata_url(&id))
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    let meta = parse_album(&body)?;
    if let Err(error) = write_json(&path, &meta) {
        eprintln!("noctura: nu pot salva albumul {id}: {error:#}");
    }
    Ok(meta)
}
