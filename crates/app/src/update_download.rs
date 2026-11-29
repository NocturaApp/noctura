//! Descarcă fișierul versiunii noi și verifică că e exact cel publicat: aceeași
//! mărime și, dacă GitHub îl dă, același sha256. Un fișier tăiat sau schimbat pe
//! drum nu ajunge să înlocuiască aplicația.

use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use anyhow::{Result, bail};
use sha2::{Digest, Sha256};

use crate::update_check::Asset;

/// Clientul are 20 de secunde pentru o cerere întreagă (`web.rs`); un pachet de
/// 100 MB pe o legătură lentă are nevoie de mult mai mult.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(30 * 60);

/// `got` ține octeții primiți până acum, pentru procentul din pastilă.
pub async fn download(
    http: &reqwest::Client,
    asset: &Asset,
    file: &Path,
    got: &Arc<AtomicU64>,
) -> Result<()> {
    got.store(0, Ordering::Relaxed);
    let mut response = http
        .get(&asset.browser_download_url)
        .timeout(DOWNLOAD_TIMEOUT)
        .send()
        .await?
        .error_for_status()?;
    let mut out = File::create(file)?;
    let mut hasher = Sha256::new();
    while let Some(chunk) = response.chunk().await? {
        out.write_all(&chunk)?;
        hasher.update(&chunk);
        got.fetch_add(chunk.len() as u64, Ordering::Relaxed);
    }
    let got = got.load(Ordering::Relaxed);
    out.sync_all()?;
    if got != asset.size {
        bail!(
            "am primit {got} octeți din {}, nu {}",
            asset.name,
            asset.size
        );
    }
    if let Some(digest) = &asset.digest {
        let ours = format!("sha256:{}", hex(&hasher.finalize()));
        if !digest.eq_ignore_ascii_case(&ours) {
            bail!(
                "{} nu are sha256-ul publicat ({ours} în loc de {digest})",
                asset.name
            );
        }
    }
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    let mut text = String::new();
    for byte in bytes {
        text.push_str(&format!("{byte:02x}"));
    }
    text
}
