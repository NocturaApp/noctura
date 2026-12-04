//! Cele două canale de actualizări. Stabil: ultimul release adevărat, pe care
//! GitHub îl dă direct (`releases/latest` sare peste pre-release-uri). Test: și
//! pre-release-urile pe care build.yml le face la fiecare push pe main. Dintre
//! ultimele release-uri îl alegem pe cel cu versiunea cea mai mare, stabil sau de
//! test, ca cine e pe canalul de test să primească și versiunile stabile.

use anyhow::{Context, Result, anyhow};

use crate::update_check::{NewRelease, Release, parse_release};
use crate::update_version::{is_newer, is_version};

const STABLE: &str = "https://api.github.com/repos/NocturaApp/noctura/releases/latest";
/// Cele mai noi release-uri, de test și stabile; build.yml păstrează doar câteva de test.
const ALL: &str = "https://api.github.com/repos/NocturaApp/noctura/releases?per_page=30";

pub fn channel_url(dev: bool) -> &'static str {
    match dev {
        true => ALL,
        false => STABLE,
    }
}

/// Răspunsul GitHub pentru `channel_url(dev)`: un release sau o listă.
pub fn read_answer(text: &str, dev: bool) -> Result<NewRelease> {
    match dev {
        true => newest_release(text),
        false => parse_release(text),
    }
}

/// Release-ul cu versiunea cea mai mare din listă. Etichetele pe care nu le
/// înțelegem (`is_version`) sunt sărite, ca să nu ascundă una bună.
pub fn newest_release(text: &str) -> Result<NewRelease> {
    let releases: Vec<Release> =
        serde_json::from_str(text).context("răspunsul GitHub nu e o listă de release-uri")?;
    let mut best: Option<NewRelease> = None;
    for release in releases {
        let release = release.into_new();
        if !is_version(&release.version) {
            continue;
        }
        let better = match &best {
            Some(best) => is_newer(&release.version, &best.version),
            None => true,
        };
        if better {
            best = Some(release);
        }
    }
    best.ok_or_else(|| anyhow!("GitHub n-a dat niciun release"))
}
