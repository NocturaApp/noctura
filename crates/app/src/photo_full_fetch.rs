//! Descărcarea unei poze mari și curățenia folderului lor: peste 300 MB se șterg
//! pozele descărcate cel mai demult. Rulează pe runtime-ul din `web.rs`, cu clientul
//! lui, ca cererea să plece pe drumul ales în Setări (VPN, proxy sau direct).

use anyhow::{Result, bail};

use crate::photo_full::{folder, forget_full, full_file, mark_full};

/// O poză de pe archive.org are de obicei 1-3 MB, deci încap câteva sute.
const MAX_BYTES: u64 = 300_000_000;

/// `true` când poza e pe disc și se poate arăta.
pub async fn fetch_full(http: reqwest::Client, key: String, url: String) -> bool {
    match download(&http, &url, &key).await {
        Ok(()) => {
            prune();
            true
        }
        Err(error) => {
            eprintln!("noctura: nu pot aduce poza {url}: {error:#}");
            false
        }
    }
}

async fn download(http: &reqwest::Client, url: &str, key: &str) -> Result<()> {
    let response = http.get(url).send().await?.error_for_status()?;
    let bytes = response.bytes().await?;
    std::fs::create_dir_all(folder())?;
    // Întâi alt nume, apoi redenumire: o poză scrisă pe jumătate nu ajunge pe ecran.
    let path = full_file(key);
    let part = path.with_extension("part");
    std::fs::write(&part, &bytes)?;
    std::fs::rename(&part, &path)?;
    if !mark_full(key) {
        let _ = std::fs::remove_file(&path);
        bail!("fișierul primit nu e o poză");
    }
    Ok(())
}

/// Peste `MAX_BYTES`, șterge pozele cele mai vechi până folderul încape din nou.
fn prune() {
    let Ok(entries) = std::fs::read_dir(folder()) else {
        return;
    };
    let mut files = Vec::new();
    let mut total = 0;
    for entry in entries.flatten() {
        if let Ok(meta) = entry.metadata()
            && let Ok(modified) = meta.modified()
        {
            total += meta.len();
            files.push((modified, meta.len(), entry.path()));
        }
    }
    files.sort();
    for (_, size, path) in files {
        if total <= MAX_BYTES {
            break;
        }
        if std::fs::remove_file(&path).is_ok() {
            total -= size;
            if let Some(name) = path.file_name() {
                forget_full(&name.to_string_lossy());
            }
        }
    }
}
