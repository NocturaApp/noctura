//! Imaginile titlurilor, pentru `img()`. Pozele mari ale titlurilor alese vin din
//! `assets/art`; miniaturile de pe Internet Archive și posterele de la add-on-uri le
//! descărcăm noi într-un folder din datele aplicației (`thumbs_fetch.rs`), fiindcă GPUI 0.2.2 nu încarcă singur
//! imagini de pe `http(s)`: aplicația nu-i dă un client HTTP. Ce e gata pe disc se
//! ține minte aici, în memorie, ca desenarea să nu întrebe discul la fiecare cadru.

use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};

use gpui::{Img, img};

use crate::archive::thumb_url;
use crate::catalog::{Art, art_path};
use crate::web::data_path;

/// Global, ca limba din `lang.rs`: o citește fiecare card, de oriunde.
static READY: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(|| Mutex::new(HashSet::new()));
static FOLDER: LazyLock<PathBuf> = LazyLock::new(|| data_path("thumbs"));

pub fn folder() -> PathBuf {
    FOLDER.clone()
}

/// Fișierul miniaturii. Identificatorii archive.org au doar litere, cifre, „.”, „-”
/// și „_”, dar orice alt semn se înlocuiește, ca numele să rămână în folder.
pub fn file_of(id: &str) -> PathBuf {
    FOLDER.join(format!("{}.jpg", safe_name(id)))
}

pub fn safe_name(id: &str) -> String {
    let mut name = String::new();
    for letter in id.chars() {
        // Cu „.jpg” la capăt, nici „..” nu mai poate ieși din folder.
        match letter.is_ascii_alphanumeric() || "-_.".contains(letter) {
            true => name.push(letter),
            false => name.push('_'),
        }
    }
    name
}

/// Numele scurt al unei poze de pe web: adresele sunt lungi și pline de „/”.
/// `DefaultHasher` se poate schimba între versiuni de Rust; atunci poza se
/// descarcă din nou, nimic mai rău.
pub fn picture_key(url: &str) -> String {
    let mut hasher = DefaultHasher::new();
    url.hash(&mut hasher);
    format!("web-{:016x}", hasher.finish())
}

/// Numele din cache și adresa de unde se descarcă imaginea unui titlu.
pub fn download_of(art: &Art) -> Option<(String, String)> {
    match art {
        Art::Asset(_) => None,
        Art::Thumb(id) => Some((id.to_string(), thumb_url(id))),
        Art::Poster(url) if url.is_empty() => None,
        Art::Poster(url) => Some((picture_key(url), url.to_string())),
    }
}

/// O poză de pe web (fundalul de la Cinemeta), dacă e deja pe disc.
pub fn web_image(url: &str) -> Option<Img> {
    let key = picture_key(url);
    match is_ready(&key) {
        true => Some(img(file_of(&key))),
        false => None,
    }
}

pub fn mark_ready(id: &str) {
    if let Ok(mut ready) = READY.lock() {
        ready.insert(id.to_string());
    }
}

pub fn is_ready(id: &str) -> bool {
    match READY.lock() {
        Ok(ready) => ready.contains(id),
        Err(_) => false,
    }
}

/// Imaginea de desenat; `None` cât miniatura încă nu e pe disc. Atunci cardul
/// rămâne doar cu fundalul lui, în loc de o imagine stricată pe care GPUI ar ține-o
/// minte așa și după ce fișierul apare.
pub fn art_image(art: &Art) -> Option<Img> {
    match art {
        Art::Asset(name) => Some(img(art_path(name))),
        Art::Thumb(id) => match is_ready(id) {
            true => Some(img(file_of(id))),
            false => None,
        },
        Art::Poster(url) => web_image(url),
    }
}
