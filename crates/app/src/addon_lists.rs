//! Listele din care se aleg add-on-uri (Setări → Surse și add-on-uri): cea
//! oficială a Stremio și cea a comunității, de pe stremio-addons.net, cu cele mai
//! populare întâi (`addon_popular.rs`). Se cer o dată, la prima intrare în Setări,
//! pe drumul ales (VPN, proxy sau direct), ca orice altă cerere a aplicației.

use noctura_addons::{Listed, parse_collection};

use crate::{cinemeta, opensubtitles, subsro};

const OFFICIAL: &str = "https://api.strem.io/addonsofficialcollection.json";
const COMMUNITY: &str = "https://stremio-addons.net/api/addon_catalog/all/stremio-addons.net.json";
/// Pagina „Popular” are câte 10 add-on-uri; primele trei pagini ajung pentru un top.
const POPULAR: &str = "https://stremio-addons.net/addons?sort=popular&page=";
const POPULAR_PAGES: u32 = 3;

#[derive(Default)]
pub struct AddonLists {
    pub official: Vec<Listed>,
    pub community: Vec<Listed>,
    /// Niciuna dintre liste n-a venit.
    pub failed: bool,
}

pub async fn fetch_lists(http: reqwest::Client) -> AddonLists {
    let official = list(&http, OFFICIAL).await;
    let community = list(&http, COMMUNITY).await;
    let mut popular = Vec::new();
    for page in 1..=POPULAR_PAGES {
        let html = text(&http, &format!("{POPULAR}{page}"))
            .await
            .unwrap_or_default();
        popular.extend(crate::addon_popular::slugs(&html));
    }
    AddonLists {
        failed: official.is_empty() && community.is_empty(),
        official,
        community: crate::addon_popular::by_popularity(community, &popular),
    }
}

async fn list(http: &reqwest::Client, url: &str) -> Vec<Listed> {
    let body = match text(http, url).await {
        Ok(body) => body,
        Err(error) => {
            eprintln!("noctura: lista de add-on-uri {url} n-a venit: {error:#}");
            return Vec::new();
        }
    };
    let mut usable = Vec::new();
    for listed in parse_collection(&body).unwrap_or_default() {
        if usable_here(&listed) {
            usable.push(listed);
        }
    }
    usable
}

async fn text(http: &reqwest::Client, url: &str) -> anyhow::Result<String> {
    Ok(http
        .get(url)
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?)
}

/// Fără cele care vin deja cu Noctura și fără cele care nu pot merge aici: un add-on
/// de pe calculatorul cu Stremio (127.0.0.1) sau unul în protocolul vechi, fără
/// `manifest.json`.
fn usable_here(listed: &Listed) -> bool {
    let link = listed.link.as_str();
    let builtin =
        link == cinemeta::LINK || link == opensubtitles::LINK || link.starts_with(subsro::HOST);
    let local = link.contains("://127.0.0.1") || link.contains("://localhost");
    !builtin && !local && link.ends_with("/manifest.json") && for_films(listed)
}

/// Noctura arată doar filme și seriale; un add-on doar cu „canale” (YouTube) sau
/// cu alte tipuri s-ar instala fără să apară nicăieri, deci nu-l mai oferim.
fn for_films(listed: &Listed) -> bool {
    for kind in &listed.manifest.types {
        if kind == "movie" || kind == "series" {
            return true;
        }
    }
    false
}
