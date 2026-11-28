//! Pozele mari, cum se văd în vizualizator: se descarcă doar când le deschizi
//! (`photo_full_fetch.rs`) și stau într-un folder din datele aplicației, cu o limită
//! de mărime. Ce e pe disc se ține minte aici, cu lățimea și înălțimea fiecărei
//! poze, ca desenarea să nu întrebe discul la fiecare cadru (la fel ca `thumbs.rs`).

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};

use crate::disk_json::short_hash;
use crate::photos_meta::PhotoFile;
use crate::thumbs::safe_name;
use crate::web::data_path;

/// Global, ca miniaturile: îl citesc grila, capul albumului și vizualizatorul.
static READY: LazyLock<Mutex<HashMap<String, (u32, u32)>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static FOLDER: LazyLock<PathBuf> = LazyLock::new(|| data_path("photos"));

pub fn folder() -> PathBuf {
    FOLDER.clone()
}

/// Numele din cache: albumul, apoi o urmă scurtă a numelui fișierului (care poate
/// avea spații sau „/”) și extensia, ca GPUI să recunoască ușor formatul.
pub fn full_key(id: &str, name: &str) -> String {
    let extension = match name.rsplit_once('.') {
        Some((_, extension)) => safe_name(&extension.to_lowercase()),
        None => "jpg".to_string(),
    };
    format!("{}~{}.{extension}", safe_name(id), short_hash(name))
}

pub fn full_file(key: &str) -> PathBuf {
    FOLDER.join(key)
}

/// Lățimea și înălțimea pozei, dacă e pe disc.
pub fn full_size(key: &str) -> Option<(u32, u32)> {
    READY.lock().ok()?.get(key).copied()
}

/// Citește doar antetul fișierului (`imagesize`), nu toată poza; `false` dacă nu e o poză.
pub fn mark_full(key: &str) -> bool {
    let Ok(size) = imagesize::size(full_file(key)) else {
        return false;
    };
    if let Ok(mut ready) = READY.lock() {
        ready.insert(key.to_string(), (size.width as u32, size.height as u32));
    }
    true
}

/// După ce curățenia a șters fișierul, ca vizualizatorul să nu-l mai caute.
pub fn forget_full(key: &str) {
    if let Ok(mut ready) = READY.lock() {
        ready.remove(key);
    }
}

/// Pozele unui album rămase pe disc de data trecută; pe runtime, nu pe firul ferestrei.
pub fn scan_album(id: &str, photos: &[PhotoFile]) {
    for photo in photos {
        let key = full_key(id, &photo.name);
        if full_file(&key).exists() {
            mark_full(&key);
        }
    }
}
