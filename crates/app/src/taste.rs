//! Ce filme a pornit omul, cel mai nou primul, în `taste.json` din datele
//! aplicației. Din ele iese rândul „Recomandate pentru tine” (`recommend.rs`).
//! Istoricul din `swell-library` nu ajunge: filmele din add-on-uri nu intră acolo,
//! iar cele văzute până la capăt dispar din „Continuă vizionarea”.

use serde::{Deserialize, Serialize};

use crate::disk_json::{read_json, write_json};
use crate::web::data_path;

const FILE: &str = "taste.json";
/// Gustul se schimbă; filmele de acum câteva sute nu mai spun mare lucru.
const MOST: usize = 200;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Taste {
    /// Id-urile filmelor pornite (IMDb sau archive.org).
    pub seen: Vec<String>,
}

impl Taste {
    /// Un film pornit din nou urcă în față, fără să apară de două ori.
    pub fn add(&mut self, id: &str) {
        self.seen.retain(|known| known != id);
        self.seen.insert(0, id.to_string());
        self.seen.truncate(MOST);
    }
}

/// Fișierul are câteva sute de id-uri: se citește repede, chiar la pornire.
pub fn read_taste() -> Taste {
    read_json(&data_path(FILE)).unwrap_or_default()
}

/// O eroare înseamnă doar că recomandările nu-l știu pe ultimul film.
pub fn save_taste(taste: &Taste) {
    if let Err(error) = write_json(&data_path(FILE), taste) {
        eprintln!("swell: nu pot salva filmele văzute: {error:#}");
    }
}
