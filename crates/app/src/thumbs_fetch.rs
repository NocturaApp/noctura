//! Descărcarea miniaturilor (Internet Archive, postere de la add-on-uri) și
//! curățenia folderului lor.
//! Rulează pe runtime-ul din `web.rs`, niciodată pe firul ferestrei. Scrierile pe
//! disc sunt mici (câțiva KB), deci le facem direct, cu `std::fs`, pe firul tokio.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use anyhow::Result;

use crate::thumbs::{file_of, folder};
use crate::thumbs_backdrop::fetch_backdrop;
use crate::thumbs_wide::make_wide;

/// Cât poate ocupa folderul. O limită în număr de poze nu spunea nimic despre
/// disc: un poster mic are 5 KB, un fundal de pe Acasă zeci de KB, iar 2000 de
/// poze ajunseseră la 68 MB. Cu fundalul lat al fiecărui card (cam 90 KB,
/// `thumbs_backdrop.rs`), 200 MB încap cam 1500 de titluri, adică tot ce vezi des.
const MAX_BYTES: u64 = 200 * 1024 * 1024;

/// Peste atât, o bucată `.part` nu mai e o descărcare în lucru.
const PART_AGE: std::time::Duration = std::time::Duration::from_secs(10 * 60);

/// Aduce poza de la `url` dacă nu e deja pe disc sub numele `key`; `true` când
/// fișierul e gata de arătat. Face și copia lată pentru carduri (`thumbs_wide.rs`).
pub async fn fetch(http: reqwest::Client, key: String, url: String) -> bool {
    let path = file_of(&key);
    if path.exists() {
        // Data nouă o ferește de curățenie: se șterg cele nefolosite de mult.
        touch(&path);
        card_picture(&http, &key, &url, &path).await;
        return true;
    }
    match download(&http, &url, &path).await {
        Ok(()) => {
            card_picture(&http, &key, &url, &path).await;
            true
        }
        Err(error) => {
            eprintln!("noctura: nu pot aduce miniatura {url}: {error:#}");
            false
        }
    }
}

/// Poza lată a cardului: fundalul titlului, dacă are (`thumbs_backdrop.rs`), altfel
/// poza lui tăiată la 16:9.
async fn card_picture(http: &reqwest::Client, key: &str, url: &str, path: &Path) {
    if !fetch_backdrop(http, key, url).await {
        make_wide(key, path);
    }
}

pub async fn download(http: &reqwest::Client, url: &str, path: &Path) -> Result<()> {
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

/// Peste `MAX_BYTES`, șterge pozele atinse cel mai demult. Șterge și bucățile
/// `.part` rămase de la o descărcare întreruptă, de exemplu când discul s-a umplut.
pub fn prune() {
    let Ok(entries) = std::fs::read_dir(folder()) else {
        return;
    };
    let mut files = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "part") {
            // Alt fir poate încă scrie în ea; una veche e sigur abandonată.
            if is_old(&entry) {
                let _ = std::fs::remove_file(&path);
            }
            continue;
        }
        if let Ok(meta) = entry.metadata() {
            if let Ok(modified) = meta.modified() {
                files.push((modified, meta.len(), path));
            }
        }
    }
    for path in over_budget(files, MAX_BYTES) {
        let _ = std::fs::remove_file(path);
    }
}

fn is_old(entry: &std::fs::DirEntry) -> bool {
    let modified = entry.metadata().and_then(|meta| meta.modified());
    match modified.map(|time| time.elapsed()) {
        Ok(Ok(age)) => age > PART_AGE,
        _ => false,
    }
}

/// Le păstrează pe cele mai noi cât încap în `budget`; restul, cele vechi, pleacă.
fn over_budget(mut files: Vec<(SystemTime, u64, PathBuf)>, budget: u64) -> Vec<PathBuf> {
    // Cele mai noi întâi.
    files.sort_by(|a, b| b.0.cmp(&a.0));
    let mut kept: u64 = 0;
    let mut gone = Vec::new();
    for (_, size, path) in files {
        kept += size;
        if kept > budget {
            gone.push(path);
        }
    }
    gone
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn the_oldest_go_once_over_budget() {
        let at = |secs| SystemTime::UNIX_EPOCH + Duration::from_secs(secs);
        let files = vec![
            (at(1), 40, PathBuf::from("vechi")),
            (at(3), 40, PathBuf::from("nou")),
            (at(2), 40, PathBuf::from("mijloc")),
        ];
        assert_eq!(
            over_budget(files.clone(), 100),
            vec![PathBuf::from("vechi")]
        );
        assert!(over_budget(files, 120).is_empty());
    }
}
