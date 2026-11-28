//! Tot ce știe aplicația despre gusturile omului, în `taste.json` din folderul
//! profilului (`viewer_path.rs`; fiecare profil are gusturile lui): pentru fiecare titlu atins, ce a făcut cu el (`Note`), ce a căutat și
//! ce a spus la prima pornire că îi place. Din ele iese profilul (`profile.rs`).
//! Istoricul din `noctura-library` nu ajunge: filmele din add-on-uri nu intră acolo.
//! Trăsăturile titlurilor atinse (genuri, actori, regizori) stau în
//! `film-facts.json`, ca un film să rămână înțeles și când iese din cataloage.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::disk_json::{read_json, write_json};
use crate::film::Film;
use crate::viewer_path::{viewer_folder, viewer_path};

const FILE: &str = "taste.json";
const FACTS: &str = "film-facts.json";

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Taste {
    /// Forma veche: doar id-urile filmelor pornite. Se mută în `films` la citire.
    pub seen: Vec<String>,
    /// Cel mai nou atins primul (`taste_events.rs`).
    pub films: Vec<Note>,
    pub searches: Vec<Searched>,
    /// Genurile Cinemeta alese la prima pornire (`setup_taste.rs`).
    pub genres: Vec<String>,
    /// Deceniile alese la prima pornire (1980, 1990…).
    pub eras: Vec<u32>,
    #[serde(skip)]
    pub facts: HashMap<String, Film>,
    /// Ce a stat sus pe Acasă la pornirea asta; se numără o dată pe pornire.
    #[serde(skip)]
    pub shown_now: HashSet<String>,
}

/// Ce a făcut omul cu un titlu. Fiecare câmp e un semnal pentru `profile.rs`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Note {
    pub id: String,
    pub title: String,
    /// Ultima atingere, în secunde de la 1970: gusturile vechi contează mai puțin.
    pub last: u64,
    pub opened: u32,
    pub plays: u32,
    /// Cel mai departe ajuns, ca parte din durată (0…1), și secunda aceea.
    pub reached: f64,
    pub seconds: f64,
    pub listed: bool,
    /// Pus în „Lista mea” și scos apoi.
    pub unlisted: bool,
    /// 👍 în detalii sau ales ca preferat la prima pornire.
    pub liked: bool,
    /// 👎 în detalii.
    pub disliked: bool,
    /// La câte porniri a stat sus pe Acasă (oboseala: arătat des, deschis deloc).
    pub shown: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Searched {
    pub text: String,
    pub at: u64,
}

pub fn now_secs() -> u64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(time) => time.as_secs(),
        Err(_) => 0,
    }
}

/// Fișierele au câteva sute de rânduri: se citesc repede, chiar la pornire.
pub fn read_taste() -> Taste {
    let mut taste: Taste = read_json(&viewer_path(FILE)).unwrap_or_default();
    taste.facts = read_json(&viewer_path(FACTS)).unwrap_or_default();
    taste.move_old_seen(now_secs());
    taste
}

pub fn save_taste(taste: &Taste) {
    save_taste_in(&viewer_folder(), taste);
}

/// În folderul dat, nu în al profilului de acum: o salvare pornită pe fundal
/// nu trebuie să ajungă la alt profil, ales între timp.
/// O eroare înseamnă doar că recomandările nu știu ultima atingere.
pub fn save_taste_in(folder: &Path, taste: &Taste) {
    if let Err(error) = write_json(&folder.join(FILE), taste) {
        eprintln!("noctura: nu pot salva gusturile: {error:#}");
    }
    if let Err(error) = write_json(&folder.join(FACTS), &taste.facts) {
        eprintln!("noctura: nu pot salva detaliile filmelor: {error:#}");
    }
}
