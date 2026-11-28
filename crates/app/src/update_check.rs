//! Află dacă a apărut o versiune nouă: întreabă GitHub care e ultimul release al
//! Noctura și îl compară cu versiunea aceasta. Pachetele nu se actualizează singure
//! (nu sunt semnate), deci tot ce putem face e să-i spunem omului că există una.
//! Cererea pleacă pe drumul ales în Confidențialitate, ca toate celelalte.

use anyhow::{Context, Result};
use serde::Deserialize;

/// Pagina pe care o deschide butonul „Versiune nouă”.
pub const RELEASES: &str = "https://github.com/NocturaApp/noctura/releases/latest";
const LATEST: &str = "https://api.github.com/repos/NocturaApp/noctura/releases/latest";

#[derive(Deserialize)]
struct Release {
    tag_name: String,
}

/// Ultima versiune publicată, fără „v” din fața etichetei („0.2.0”).
pub async fn latest_version(http: &reqwest::Client) -> Result<String> {
    let text = http
        .get(LATEST)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    let release: Release =
        serde_json::from_str(&text).context("răspunsul GitHub nu e un release")?;
    Ok(release.tag_name.trim_start_matches('v').to_string())
}

/// `latest` e mai nouă decât `current`? Se compară pe numere („0.10.0” > „0.9.0”);
/// o etichetă pe care n-o înțelegem nu e niciodată „mai nouă”.
pub fn is_newer(latest: &str, current: &str) -> bool {
    match (numbers(latest), numbers(current)) {
        (Some(latest), Some(current)) => latest > current,
        _ => false,
    }
}

fn numbers(version: &str) -> Option<Vec<u32>> {
    let mut parts = Vec::new();
    for part in version.split('.') {
        parts.push(part.parse().ok()?);
    }
    Some(parts)
}
