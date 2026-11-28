//! O subtitrare din `subtitles/{type}/{id}.json`: limba și linkul fișierului.
//! Playerul o va încărca direct în mpv (încă nu e legată în aplicație).

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Subtitle {
    pub id: Option<String>,
    pub url: String,
    /// Codul limbii, de obicei pe trei litere („rum”, „eng”).
    pub lang: String,
}
