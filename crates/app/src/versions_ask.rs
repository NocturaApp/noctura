//! Cererile pentru variante, în afara ferestrei: ce id se cere (titlul sau
//! episodul) și întrebarea tuturor add-on-urilor deodată, pe runtime-ul tokio.
//! Un add-on care dă eroare doar lipsește din listă.

use noctura_addons::Addon;

use crate::catalog::{Details, Origin};
use crate::versions::Version;

/// Tipul și id-ul de cerut: episodul ales la un serial, altfel titlul.
pub fn stream_target(d: &Details, episode: usize) -> Option<(String, String)> {
    if let Some(meta) = &d.meta
        && let Some(chosen) = meta.episodes.get(episode)
    {
        // Un capitol de pe archive.org pe care Cinemeta nu-l știe n-are ce cere.
        if chosen.id.is_empty() {
            return None;
        }
        let kind = meta.stremio_kind.clone().unwrap_or("series".to_string());
        return Some((kind, chosen.id.clone()));
    }
    match &d.item.origin {
        Origin::Addon { kind } => Some((kind.to_string(), d.item.id.to_string())),
        Origin::Archive => {
            let meta = d.meta.as_ref()?;
            Some((meta.stremio_kind.clone()?, meta.stremio_id.clone()?))
        }
    }
}

pub async fn ask_all(
    http: reqwest::Client,
    addons: Vec<Addon>,
    kind: String,
    id: String,
) -> Vec<Version> {
    let mut tasks = Vec::new();
    for addon in addons {
        let (http, kind, id) = (http.clone(), kind.clone(), id.clone());
        tasks.push(tokio::spawn(async move {
            let found = addon.streams(&http, &kind, &id).await;
            (addon.manifest.name, found)
        }));
    }
    let mut list = Vec::new();
    for task in tasks {
        let Ok((addon, found)) = task.await else {
            continue;
        };
        let streams = match found {
            Ok(streams) => streams,
            Err(error) => {
                eprintln!("noctura: {addon} n-a dat variante: {error:#}");
                continue;
            }
        };
        for stream in streams {
            if let Some(play) = stream.play() {
                let label = stream.label();
                list.push(Version {
                    addon: addon.clone(),
                    label,
                    play,
                });
            }
        }
    }
    list
}
