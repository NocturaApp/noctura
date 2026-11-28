//! Ce e în folderul de cache: câte o intrare pentru fiecare torrent (folderul lui,
//! sau fișierul, la un torrent cu un singur fișier), cu spațiul ocupat cu adevărat
//! pe disc și momentul în care a fost deschis ultima dată.
//!
//! „Deschis ultima dată” e data modificării intrării: `touch` o pune pe „acum” la
//! fiecare „Redă”. librqbit scrie în fișierele din folder, nu în folder, deci data
//! folderului nu se schimbă cât se descarcă filmul.

use std::fs::{self, File, Metadata};
use std::path::Path;
use std::time::SystemTime;

pub struct Entry {
    /// Numele din folderul de cache, de exemplu `Sintel`.
    pub name: String,
    /// Octeții ocupați pe disc.
    pub bytes: u64,
    pub opened: SystemTime,
}

/// Toate intrările din cache; un folder care nu se poate citi dă o listă goală.
pub fn scan(folder: &Path) -> Vec<Entry> {
    let mut entries = Vec::new();
    let Ok(list) = fs::read_dir(folder) else {
        return entries;
    };
    for item in list.flatten() {
        let name = item.file_name().to_string_lossy().into_owned();
        // Fișierele ascunse nu sunt filme: `.pieces` (vezi `pieces.rs`), `.DS_Store`.
        if name.starts_with('.') {
            continue;
        }
        let Ok(meta) = item.metadata() else {
            continue;
        };
        entries.push(Entry {
            name,
            bytes: disk_bytes(&item.path()),
            opened: meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
        });
    }
    entries
}

/// Cât ocupă pe disc un fișier sau un folder cu tot ce e în el.
pub fn disk_bytes(path: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return 0;
    };
    if !meta.is_dir() {
        return allocated(&meta);
    }
    let mut total = 0;
    if let Ok(list) = fs::read_dir(path) {
        for item in list.flatten() {
            total += disk_bytes(&item.path());
        }
    }
    total
}

/// librqbit creează fișierele la mărimea lor finală, dar goale („sparse”): un film
/// abia început pare de 3 GB și ocupă 100 MB. Numărăm blocurile scrise cu adevărat.
#[cfg(unix)]
fn allocated(meta: &Metadata) -> u64 {
    use std::os::unix::fs::MetadataExt;
    meta.blocks() * 512
}

#[cfg(not(unix))]
fn allocated(meta: &Metadata) -> u64 {
    meta.len()
}

/// Ține minte că intrarea tocmai a fost deschisă. O eroare nu e gravă: în cel
/// mai rău caz filmul pare mai vechi și pleacă ceva mai devreme din cache.
pub fn touch(path: &Path) {
    let opened = File::open(path).and_then(|file| file.set_modified(SystemTime::now()));
    if let Err(error) = opened {
        eprintln!("noctura-torrent: nu pot marca {path:?} ca deschis: {error}");
    }
}

/// Șterge intrarea de pe disc, folder sau fișier.
pub fn remove(path: &Path) -> std::io::Result<()> {
    match path.is_dir() {
        true => fs::remove_dir_all(path),
        false => fs::remove_file(path),
    }
}
