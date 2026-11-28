//! Subtitrările pentru filmul din player, în afara ferestrei, pe runtime-ul din
//! `web.rs`: întrebăm add-on-urile care știu `subtitles`, alegem una pe limbă
//! (`subs_pick.rs`) și le descărcăm într-un folder temporar. Le descărcăm noi, cu
//! clientul aplicației, și nu le lăsăm pe mpv să le ia de la link: mpv ar ieși pe
//! internet pe lângă VPN sau proxy.

use std::path::PathBuf;

use swell_addons::{Addon, Subtitle};

use crate::disk_json::short_hash;
use crate::lang::Lang;
use crate::subs_pick::{lang_label, pick};

/// O subtitrare descărcată, gata pentru `sub-add`.
pub struct SubFile {
    /// Numele limbii, deja în limba aplicației („Română”).
    pub label: String,
    pub path: PathBuf,
}

pub async fn fetch_all(
    http: reqwest::Client,
    addons: Vec<Addon>,
    kind: String,
    id: String,
    lang: Lang,
) -> Vec<SubFile> {
    let found = ask_all(&http, addons, &kind, &id).await;
    let mut files = Vec::new();
    for subtitle in pick(found, lang) {
        match download(&http, &subtitle).await {
            Ok(path) => {
                let label = lang_label(&subtitle.lang);
                eprintln!("swell: subtitrarea {label} e descărcată");
                files.push(SubFile { label, path });
            }
            Err(error) => eprintln!(
                "swell: subtitrarea {} nu s-a descărcat: {error:#}",
                subtitle.url
            ),
        }
    }
    files
}

/// Toate subtitrările, de la toate add-on-urile; unul care dă eroare doar lipsește.
async fn ask_all(
    http: &reqwest::Client,
    addons: Vec<Addon>,
    kind: &str,
    id: &str,
) -> Vec<Subtitle> {
    let mut all = Vec::new();
    for addon in addons {
        match addon.subtitles(http, kind, id).await {
            Ok(mut found) => {
                eprintln!(
                    "swell: {} a dat {} subtitrări",
                    addon.manifest.name,
                    found.len()
                );
                all.append(&mut found);
            }
            Err(error) => eprintln!(
                "swell: {} n-a dat subtitrări: {error:#}",
                addon.manifest.name
            ),
        }
    }
    all
}

/// Fișierul ajunge în folderul temporar al sistemului, care se curăță singur.
async fn download(http: &reqwest::Client, subtitle: &Subtitle) -> anyhow::Result<PathBuf> {
    let response = http.get(&subtitle.url).send().await?.error_for_status()?;
    let bytes = response.bytes().await?;
    let folder = std::env::temp_dir().join("swell-subtitles");
    std::fs::create_dir_all(&folder)?;
    let path = folder.join(format!("{}.srt", short_hash(&subtitle.url)));
    std::fs::write(&path, &bytes)?;
    Ok(path)
}
