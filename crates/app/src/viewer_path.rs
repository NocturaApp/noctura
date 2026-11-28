//! Unde stau datele profilului de acum: gusturile, istoricul, „Lista mea” și
//! limba. E o valoare globală, ca la limbă (`lang.rs`): o citesc funcțiile care
//! scriu pe disc din toată aplicația, iar altfel ar trebui trimisă prin toate.
//! Până alege cineva un profil, e folderul Noctura, adică profilul principal.

use std::path::PathBuf;
use std::sync::Mutex;

static FOLDER: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Folderul Noctura din datele aplicației (pe macOS, ~/Library/Application Support/Noctura).
pub fn noctura_root() -> PathBuf {
    let data = dirs::data_dir().unwrap_or_else(std::env::temp_dir);
    data.join("Noctura")
}

pub fn set_folder(folder: PathBuf) {
    if let Ok(mut now) = FOLDER.lock() {
        *now = Some(folder);
    }
}

/// Folderul profilului de acum.
pub fn viewer_folder() -> PathBuf {
    let folder = match FOLDER.lock() {
        Ok(now) => now.clone(),
        Err(_) => None,
    };
    folder.unwrap_or_else(noctura_root)
}

/// Un fișier din folderul profilului de acum.
pub fn viewer_path(name: &str) -> PathBuf {
    viewer_folder().join(name)
}
