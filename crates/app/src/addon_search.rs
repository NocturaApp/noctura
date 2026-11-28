//! Căutarea în add-on-urile instalate, lângă sursele din `indexers/`: fiecare
//! catalog în care se poate căuta după text primește textul. Cinemeta caută doar
//! când omul are și un add-on de stream-uri: altfel titlurile găsite n-ar avea de
//! unde să se redea, iar căutarea s-ar umple de filme care nu pornesc.

use noctura_addons::{Addon, Preview};

/// Ce au adus add-on-urile, ca `web_search::Found`.
pub struct AddonsFound {
    pub previews: Vec<Preview>,
    pub searched: usize,
    pub failed: usize,
}

/// Add-on-urile de întrebat: cele pornite cu catalog de căutare, plus Cinemeta.
pub fn search_list(active: &[Addon], cinemeta: Option<Addon>) -> Vec<Addon> {
    let mut list = Vec::new();
    let mut streams = false;
    for addon in active {
        streams = streams || addon.manifest.has("stream");
        if !addon.manifest.search_catalogs().is_empty() {
            list.push(addon.clone());
        }
    }
    if let Some(cinemeta) = cinemeta
        && streams
    {
        list.push(cinemeta);
    }
    list
}

pub async fn search_addons(
    http: reqwest::Client,
    addons: Vec<Addon>,
    query: String,
) -> AddonsFound {
    let mut tasks = Vec::new();
    for addon in addons {
        let (http, query) = (http.clone(), query.clone());
        tasks.push(tokio::spawn(async move {
            search_one(&http, &addon, &query).await
        }));
    }
    let mut found = AddonsFound {
        previews: Vec::new(),
        searched: tasks.len(),
        failed: 0,
    };
    for task in tasks {
        match task.await {
            Ok(Some(previews)) => found.previews.extend(previews),
            Ok(None) | Err(_) => found.failed += 1,
        }
    }
    found
}

/// `None` când niciun catalog al add-on-ului n-a răspuns.
async fn search_one(http: &reqwest::Client, addon: &Addon, query: &str) -> Option<Vec<Preview>> {
    let mut previews = Vec::new();
    let mut answered = false;
    for catalog in addon.manifest.search_catalogs() {
        match addon.search(http, &catalog, query).await {
            Ok(found) => {
                answered = true;
                previews.extend(found);
            }
            Err(error) => eprintln!("noctura: {}: {error:#}", addon.manifest.name),
        }
    }
    match answered {
        true => Some(previews),
        false => None,
    }
}
