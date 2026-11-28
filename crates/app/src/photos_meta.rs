//! Metadatele unui album de poze, din `archive.org/metadata/{id}`: data, autorul,
//! drepturile și lista fișierelor JPEG/PNG, fiecare cu miniatura făcută de
//! archive.org („…_thumb.jpg”). Se ține pe disc (`photos_web.rs`), deci are serde.

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::archive_meta::text;
use crate::photos_files::photo_files;
use crate::photos_rights::{Rights, rights_of};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AlbumMeta {
    pub title: String,
    /// Data pozelor, doar dacă nu e de fapt ziua în care au fost încărcate.
    pub date: Option<String>,
    pub creator: Option<String>,
    pub rights: Option<Rights>,
    pub photos: Vec<PhotoFile>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PhotoFile {
    /// Numele fișierului în item, ca „AS11-40-5903.jpg”.
    pub name: String,
    /// Titlul dat de cel care a încărcat poza, dacă există.
    pub title: Option<String>,
    /// Miniatura făcută de archive.org, tot un fișier din item.
    pub thumb: Option<String>,
    pub size: Option<u64>,
}

pub fn parse_album(body: &str) -> Result<AlbumMeta> {
    let Ok(root) = serde_json::from_str::<Value>(body) else {
        bail!("răspunsul nu e JSON valid");
    };
    let Some(Value::Object(fields)) = root.get("metadata") else {
        bail!("albumul nu există pe Internet Archive");
    };
    let photos = match root.get("files") {
        Some(Value::Array(files)) => photo_files(files),
        _ => Vec::new(),
    };
    Ok(AlbumMeta {
        title: text(fields, "title").unwrap_or_default(),
        date: photo_date(fields),
        creator: creator(fields),
        rights: rights_of(fields),
        photos,
    })
}

/// `date` e adesea ziua încărcării, nu a pozelor (Apollo 11 ar apărea „2016”).
/// O arătăm doar când anul ei diferă de anul încărcării.
fn photo_date(fields: &Map<String, Value>) -> Option<String> {
    let date = text(fields, "date")?;
    let added = text(fields, "addeddate").or_else(|| text(fields, "publicdate"));
    match added {
        Some(added) if added.get(..4) == date.get(..4) => None,
        _ => Some(date),
    }
}

/// O adresă de e-mail nu e un autor pe care să-l arătăm.
fn creator(fields: &Map<String, Value>) -> Option<String> {
    let creator = text(fields, "creator")?;
    match creator.contains('@') {
        true => None,
        false => Some(creator),
    }
}
