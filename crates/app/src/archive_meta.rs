//! Metadatele unui titlu de pe Internet Archive, din `archive.org/metadata/{id}`:
//! titlul, anul, descrierea, durata, licența și fișierul video care se redă.
//! Răspunsul se citește ca `Value`, câmp cu câmp, fiindcă archive.org dă același
//! câmp uneori ca text, alteori ca listă de texte sau ca număr.

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::archive_text::{license, minutes, strip_html};
use crate::archive_video::{VideoFile, pick_video};

/// Ce arată fereastra de detalii și imaginea mare despre un titlu. Se ține și pe
/// disc (`swell_meta.rs`), ca detaliile să se vadă și fără internet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Meta {
    pub title: String,
    pub year: Option<u32>,
    /// Descrierea, fără etichete HTML; poate fi goală.
    pub about: String,
    pub minutes: Option<u32>,
    pub license: Option<License>,
    pub creator: Option<String>,
    /// Fișierul pe care îl alege și motorul de torrent: cel mai mare video.
    pub video: Option<VideoFile>,
}

/// Licența titlului: domeniul public se traduce la desenare, restul e un nume scurt.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum License {
    PublicDomain,
    Named(String),
}

impl Meta {
    /// „2010 · 15 min”, din ce se știe; gol dacă nu se știe nimic.
    pub fn line(&self) -> String {
        let mut parts = Vec::new();
        if let Some(year) = self.year {
            parts.push(year.to_string());
        }
        if let Some(minutes) = self.minutes {
            parts.push(format!("{minutes} min"));
        }
        parts.join(" · ")
    }
}

/// `hint` e bucata din numele fișierului, ca la motorul de torrent (`Item::file`).
pub fn parse(body: &str, hint: Option<&str>) -> Result<Meta> {
    let Ok(root) = serde_json::from_str::<Value>(body) else {
        bail!("răspunsul nu e JSON valid");
    };
    // Pentru un identificator necunoscut archive.org răspunde `{}`, nu cu o eroare.
    let Some(Value::Object(fields)) = root.get("metadata") else {
        bail!("titlul nu există pe Internet Archive");
    };
    let video = match root.get("files") {
        Some(Value::Array(files)) => pick_video(files, hint),
        _ => None,
    };
    // Durata din metadate are prioritate; altfel o spune fișierul video.
    let mut length = minutes(&text(fields, "runtime").unwrap_or_default());
    if length.is_none()
        && let Some(file) = &video
    {
        length = file.minutes;
    }
    Ok(Meta {
        title: text(fields, "title").unwrap_or_default(),
        year: year(fields),
        about: strip_html(&text(fields, "description").unwrap_or_default()),
        minutes: length,
        license: text(fields, "licenseurl").map(|url| license(&url)),
        creator: text(fields, "creator"),
        video,
    })
}

/// Un câmp ca text; dintr-o listă se ia primul element, ca în `swell-indexers`.
pub fn text(fields: &Map<String, Value>, name: &str) -> Option<String> {
    let found = match fields.get(name)? {
        Value::String(text) => text.trim().to_string(),
        Value::Number(number) => number.to_string(),
        Value::Array(items) => match items.first()? {
            Value::String(text) => text.trim().to_string(),
            _ => return None,
        },
        _ => return None,
    };
    match found.is_empty() {
        true => None,
        false => Some(found),
    }
}

/// `year` dacă există, altfel începutul lui `date` („2010-09-30”).
fn year(fields: &Map<String, Value>) -> Option<u32> {
    for name in ["year", "date"] {
        if let Some(found) = text(fields, name) {
            let start: String = found.chars().take(4).collect();
            if let Ok(year) = start.parse() {
                return Some(year);
            }
        }
    }
    None
}
