//! Descărcarea miniaturilor (Internet Archive, postere de la add-on-uri) și
//! curățenia folderului lor.
//! Rulează pe runtime-ul din `web.rs`, niciodată pe firul ferestrei. Scrierile pe
//! disc sunt mici (câțiva KB), deci le facem direct, cu `std::fs`, pe firul tokio.

use std::path::Path;
use std::time::SystemTime;

use anyhow::Result;

use crate::thumbs::{file_of, folder};

/// Cam 5 KB fiecare, deci folderul rămâne sub ~10 MB.
const MAX_THUMBS: usize = 2000;

/// Aduce poza de la `url` dacă nu e deja pe disc sub numele `key`; `true` când
/// fișierul e gata de arătat.
pub async fn fetch(http: reqwest::Client, key: String, url: String) -> bool {
    let path = file_of(&key);
    if path.exists() {
        // Data nouă o ferește de curățenie: se șterg cele nefolosite de mult.
        touch(&path);
        return true;
    }
    match download(&http, &url, &path).await {
        Ok(()) => true,
        Err(error) => {
            eprintln!("swell: nu pot aduce miniatura {url}: {error:#}");
            false
        }
    }
}

async fn download(http: &reqwest::Client, url: &str, path: &Path) -> Result<()> {
    let response = http.get(url).send().await?.error_for_status()?;
    let bytes = response.bytes().await?;
    std::fs::create_dir_all(folder())?;
    // Întâi alt nume, apoi redenumire: un fișier scris pe jumătate nu ajunge pe ecran.
    let part = path.with_extension("part");
    std::fs::write(&part, &bytes)?;
    std::fs::rename(&part, path)?;
    Ok(())
}

fn touch(path: &Path) {
    if let Ok(file) = std::fs::File::options().append(true).open(path) {
        let _ = file.set_modified(SystemTime::now());
    }
}

/// Peste `MAX_THUMBS` fișiere, le șterge pe cele atinse cel mai demult.
pub fn prune() {
    let Ok(entries) = std::fs::read_dir(folder()) else {
        return;
    };
    let mut files = Vec::new();
    for entry in entries.flatten() {
        if let Ok(modified) = entry.metadata().and_then(|meta| meta.modified()) {
            files.push((modified, entry.path()));
        }
    }
    if files.len() <= MAX_THUMBS {
        return;
    }
    files.sort();
    let extra = files.len() - MAX_THUMBS;
    for (_, path) in files.iter().take(extra) {
        let _ = std::fs::remove_file(path);
    }
}
