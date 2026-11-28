//! O subtitrare din `subtitles/{type}/{id}.json`: limba și linkul fișierului.
//! Aplicația o descarcă prin clientul ei și o dă lui mpv (vezi `subs_fetch.rs` din app).

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Subtitle {
    pub id: Option<String>,
    pub url: String,
    /// Codul limbii, de obicei pe trei litere („rum”, „eng”).
    pub lang: String,
}
