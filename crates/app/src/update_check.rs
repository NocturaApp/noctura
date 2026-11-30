//! Află dacă a apărut o versiune nouă: întreabă GitHub care e ultimul release al
//! Noctura și îl compară cu versiunea aceasta. Din răspuns păstrăm și fișierele
//! release-ului (nume, mărime, sha256), ca actualizarea să știe ce descarcă și să
//! verifice că a primit exact acel fișier (`update_download.rs`). Cererea pleacă pe
//! drumul ales în Confidențialitate, ca toate celelalte.

use anyhow::{Context, Result, anyhow};
use serde::Deserialize;

const LATEST: &str = "https://api.github.com/repos/NocturaApp/noctura/releases/latest";

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    assets: Vec<Asset>,
}

/// Un fișier din release, ca `noctura-macos-arm64.zip`.
#[derive(Deserialize, Clone, Debug)]
pub struct Asset {
    pub name: String,
    pub size: u64,
    pub browser_download_url: String,
    /// „sha256:…”; GitHub îl calculează singur la încărcare. Release-urile vechi nu-l au.
    #[serde(default)]
    pub digest: Option<String>,
}

/// Ultimul release: versiunea fără „v” („0.2.0”), pagina lui și fișierele.
#[derive(Clone, Debug)]
pub struct NewRelease {
    pub version: String,
    pub page: String,
    pub assets: Vec<Asset>,
}

impl NewRelease {
    pub fn asset(&self, name: &str) -> Option<Asset> {
        for asset in &self.assets {
            if asset.name == name {
                return Some(asset.clone());
            }
        }
        None
    }

    /// Release-ul are deja fișierul sistemului acesta (`platform_file`)? Fiecare
    /// sistem își publică pachetele când îi e gata build-ul, deci un release poate
    /// avea o vreme doar Windows și Linux. Fără fișier cunoscut nu așteptăm nimic.
    pub fn is_ready_for(&self, file: Option<&str>) -> bool {
        match file {
            Some(name) => self.asset(name).is_some(),
            None => true,
        }
    }
}

/// Întreabă pe fiecare drum (`update_route.rs`), până răspunde unul.
pub async fn latest_release_on(clients: &[reqwest::Client]) -> Result<NewRelease> {
    let mut last = anyhow!("niciun drum spre GitHub");
    for http in clients {
        match latest_release(http).await {
            Ok(release) => return Ok(release),
            Err(error) => {
                eprintln!("noctura: GitHub nu răspunde pe drumul acesta: {error:#}");
                last = error;
            }
        }
    }
    Err(last)
}

async fn latest_release(http: &reqwest::Client) -> Result<NewRelease> {
    let text = http
        .get(LATEST)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    parse_release(&text)
}

pub fn parse_release(text: &str) -> Result<NewRelease> {
    let release: Release =
        serde_json::from_str(text).context("răspunsul GitHub nu e un release")?;
    Ok(NewRelease {
        version: release.tag_name.trim_start_matches('v').to_string(),
        page: release.html_url,
        assets: release.assets,
    })
}
