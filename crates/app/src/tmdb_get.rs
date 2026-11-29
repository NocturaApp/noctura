//! O cerere de citire la TMDB cu cheia proiectului (`tmdb.rs`), pentru studiouri
//! (`tmdb_studios.rs`, `tmdb_company.rs`). Spune separat când titlul nu există
//! (404), ca răspunsul să se poată ține minte, și când cheia e refuzată: atunci
//! nu mai întrebăm până la repornire (același semn ca în `tmdb_local.rs`).

use std::sync::atomic::Ordering;
use std::time::Duration;

use anyhow::Result;
use reqwest::StatusCode;

use crate::tmdb::KEY;
use crate::tmdb_local::REFUSED;

/// Cererile astea merg pe fundal; nimeni nu le așteaptă, dar nici nu le lăsăm agățate.
const WAIT: Duration = Duration::from_secs(15);

pub enum Got {
    /// Corpul răspunsului (JSON).
    Found(String),
    Missing,
    KeyRefused,
}

pub async fn tmdb_get(http: &reqwest::Client, url: &str) -> Result<Got> {
    if REFUSED.load(Ordering::Relaxed) {
        return Ok(Got::KeyRefused);
    }
    let response = http.get(url).bearer_auth(KEY).timeout(WAIT).send().await?;
    match response.status() {
        StatusCode::UNAUTHORIZED => {
            eprintln!("noctura: TMDB refuză cheia; studiourile rămân necunoscute");
            REFUSED.store(true, Ordering::Relaxed);
            Ok(Got::KeyRefused)
        }
        StatusCode::NOT_FOUND => Ok(Got::Missing),
        _ => Ok(Got::Found(response.error_for_status()?.text().await?)),
    }
}
