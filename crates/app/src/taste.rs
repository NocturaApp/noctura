//! Tot ce știe aplicația despre gusturile omului, în `taste.json` din folderul
//! profilului (`viewer_path.rs`; fiecare profil are gusturile lui): pentru fiecare titlu atins, ce a făcut cu el (`Note`), ce a căutat și
//! ce a spus la prima pornire că îi place. Din ele iese profilul (`profile.rs`).
//! Istoricul din `noctura-library` nu ajunge: filmele din add-on-uri nu intră acolo.
//! Trăsăturile titlurilor atinse (genuri, actori, regizori) stau în
//! `film-facts.json`, ca un film să rămână înțeles și când iese din cataloage.

use std::path::Path;

use crate::disk_json::{read_json, write_json};
use crate::viewer_path::{viewer_folder, viewer_path};

pub use noctura_core::taste::{Note, Taste, now_secs};

const FILE: &str = "taste.json";
const FACTS: &str = "film-facts.json";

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
