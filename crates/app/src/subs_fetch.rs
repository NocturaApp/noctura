//! Subtitrările pentru filmul din player, în afara ferestrei, pe runtime-ul din
//! `web.rs`: întrebăm add-on-urile care știu `subtitles`, alegem una pe limbă
//! (`subs_pick.rs`) și descărcăm primele într-un folder temporar; restul rămân
//! oferte, descărcate când omul le alege (`noctura_subs_more.rs`). Le descărcăm noi, cu
//! clientul aplicației, și nu le lăsăm pe mpv să le ia de la link: mpv ar ieși pe
//! internet pe lângă VPN sau proxy.

use std::path::PathBuf;

use noctura_addons::{Addon, Subtitle};

use crate::disk_json::short_hash;
use crate::lang::Lang;
use crate::subs_lang::{lang_key, lang_label};
use crate::subs_pick::{app_key, pick};

/// O subtitrare descărcată, gata pentru `sub-add`.
pub struct SubFile {
    /// Numele limbii, deja în limba aplicației („Română”).
    pub label: String,
    /// Codul limbii („ro”), ca la `lang_key`: după el se ține minte alegerea.
    pub key: String,
    pub path: PathBuf,
}

/// O limbă găsită, dar nedescărcată încă; se descarcă dacă omul o alege.
#[derive(Clone)]
pub struct SubOffer {
    pub label: String,
    pub subtitle: Subtitle,
}

/// Ce a adus cererea: fișierele gata și limbile rămase, după nume.
pub struct Fetched {
    pub files: Vec<SubFile>,
    pub later: Vec<SubOffer>,
}

pub async fn fetch_all(
    http: reqwest::Client,
    addons: Vec<Addon>,
    kind: String,
    id: String,
    wanted: String,
    lang: Lang,
) -> Fetched {
    let found = ask_all(&http, addons, &kind, &id).await;
    let mut files = Vec::new();
    let mut later = Vec::new();
    for subtitle in pick(found, &wanted) {
        let label = lang_label(&subtitle.lang);
        // De la început doar limba dorită, a aplicației și engleza; restul la cerere,
        // pentru că OpenSubtitles răspunde „429 Too Many Requests” la prea multe descărcări.
        let key = lang_key(&subtitle.lang);
        if key != wanted && key != app_key(lang) && key != "en" {
            later.push(SubOffer { label, subtitle });
            continue;
        }
        if let Some(file) = fetch_one(http.clone(), SubOffer { label, subtitle }).await {
            files.push(file);
        }
    }
    later.sort_by(|a, b| a.label.cmp(&b.label));
    Fetched { files, later }
}

/// Una singură, la începutul filmului sau când e aleasă din meniul playerului.
pub async fn fetch_one(http: reqwest::Client, offer: SubOffer) -> Option<SubFile> {
    match download(&http, &offer.subtitle).await {
        Ok(path) => {
            eprintln!("noctura: subtitrarea {} e descărcată", offer.label);
            Some(SubFile {
                label: offer.label,
                key: lang_key(&offer.subtitle.lang),
                path,
            })
        }
        Err(error) => {
            eprintln!(
                "noctura: subtitrarea {} nu s-a descărcat: {error:#}",
                offer.subtitle.url
            );
            None
        }
    }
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
                    "noctura: {} a dat {} subtitrări",
                    addon.manifest.name,
                    found.len()
                );
                all.append(&mut found);
            }
            Err(error) => eprintln!(
                "noctura: {} n-a dat subtitrări: {error:#}",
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
    let folder = std::env::temp_dir().join("noctura-subtitles");
    std::fs::create_dir_all(&folder)?;
    // Subs.ro dă WebVTT; extensia îi spune lui mpv cum să-l citească.
    let extension = match subtitle.url.ends_with(".vtt") {
        true => "vtt",
        false => "srt",
    };
    let path = folder.join(format!("{}.{extension}", short_hash(&subtitle.url)));
    std::fs::write(&path, &bytes)?;
    Ok(path)
}
