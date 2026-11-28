//! Textele mici de pe ecranul Poze, făcute din metadatele de la archive.org:
//! rândul de sub numele albumului și cel de lângă numele pozei deschise. Ce lipsește
//! din metadate (aparatul, de exemplu) nu apare deloc, în loc să fie ghicit.

use crate::archive_video::size_text;
use crate::photos_meta::{AlbumMeta, PhotoFile};
use crate::photos_rights::rights_text;

/// „Ken Johnston Sr. · Domeniu public · 1867-1868”, cu ce se știe.
pub fn album_note(meta: &AlbumMeta) -> String {
    let mut parts = Vec::new();
    if let Some(creator) = &meta.creator {
        parts.push(creator.clone());
    }
    if let Some(rights) = &meta.rights {
        parts.push(rights_text(rights));
    }
    if let Some(date) = &meta.date {
        parts.push(date.clone());
    }
    parts.join(" · ")
}

/// Titlul dat pozei, altfel numele fișierului fără „.jpg”.
pub fn photo_name(photo: &PhotoFile) -> String {
    if let Some(title) = &photo.title {
        return title.clone();
    }
    match photo.name.rsplit_once('.') {
        Some((stem, _)) => stem.to_string(),
        None => photo.name.clone(),
    }
}

/// „4096 × 4096 · 2 MB · 1868”: mărimea vine din fișierul descărcat, deci apare
/// abia după ce poza mare e pe disc.
pub fn photo_facts(meta: &AlbumMeta, photo: &PhotoFile, pixels: Option<(u32, u32)>) -> String {
    let mut parts = Vec::new();
    if let Some((width, height)) = pixels {
        parts.push(format!("{width} × {height}"));
    }
    if let Some(size) = photo.size {
        parts.push(bytes_text(size));
    }
    if let Some(date) = &meta.date {
        parts.push(date.clone());
    }
    parts.join(" · ")
}

/// `size_text` scrie „0 MB” sub un megaoctet; pozele mici au nevoie de KB.
fn bytes_text(bytes: u64) -> String {
    match bytes < 1_000_000 {
        true => format!("{} KB", bytes / 1000),
        false => size_text(bytes),
    }
}
