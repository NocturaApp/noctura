//! O cerere GET către un add-on, cu răbdare. Unele oglinzi (de exemplu
//! torrentio.stremio.ru) răspund „429, prea multe cereri” la a doua cerere venită
//! în mai puțin de o secundă, oricine ar întreba, și cer în `retry-after` două
//! secunde de pauză. Acasă cere mai multe cataloage deodată, deci fără răbdare
//! aproape toate ar cădea. Așteptăm și mai încercăm de câteva ori.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::time::Duration;

use anyhow::{Context, Result};
use reqwest::StatusCode;

/// De câte ori încercăm în total înainte să renunțăm.
const TRIES: u32 = 6;

pub async fn get(http: &reqwest::Client, url: &str) -> Result<String> {
    let mut tried = 1;
    loop {
        let response = http
            .get(url)
            .send()
            .await
            .with_context(|| format!("add-on-ul nu răspunde ({url})"))?;
        if response.status() != StatusCode::TOO_MANY_REQUESTS || tried == TRIES {
            let response = response
                .error_for_status()
                .with_context(|| format!("add-on-ul a răspuns cu o eroare ({url})"))?;
            return Ok(response.text().await?);
        }
        tried += 1;
        tokio::time::sleep(pause()).await;
    }
}

/// Două secunde, cât cere serverul, plus până la o secundă la întâmplare: cererile
/// pornite deodată nu se mai întorc toate în aceeași clipă, ca să se lovească iar.
fn pause() -> Duration {
    let random = RandomState::new().build_hasher().finish();
    Duration::from_millis(2000 + random % 1000)
}
