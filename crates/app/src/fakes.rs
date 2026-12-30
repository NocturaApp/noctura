//! Torentele dovedite false (un program în loc de film), ținute minte între porniri,
//! ca „Redă” să nu le mai recomande niciodată. Un fișier text, un infohash pe rând,
//! ca la `keep.rs`: lista e prea mică pentru o tabelă în bibliotecă.

use std::path::PathBuf;

use crate::noctura::Noctura;
use crate::pick_group::info_hash;
use crate::versions::Version;

pub fn load() -> Vec<String> {
    let Some(path) = saved_path() else {
        return Vec::new();
    };
    let text = std::fs::read_to_string(path).unwrap_or_default();
    text.lines().map(str::to_string).collect()
}

/// O eroare nu e gravă: falsul e verificat oricum din nou la fiecare pornire.
fn save(fakes: &[String]) {
    let Some(path) = saved_path() else {
        return;
    };
    if let Err(error) = std::fs::write(&path, fakes.join("\n")) {
        eprintln!("noctura: nu pot salva torentele false: {error}");
    }
}

fn saved_path() -> Option<PathBuf> {
    Some(dirs::data_dir()?.join("Noctura").join("fakes"))
}

/// Variantele fără torentele știute ca false.
pub fn without_fakes(list: &[Version], fakes: &[String]) -> Vec<Version> {
    let mut good = Vec::new();
    for version in list {
        let known = match info_hash(&version.play) {
            Some(hash) => fakes.contains(&hash),
            None => false,
        };
        if !known {
            good.push(version.clone());
        }
    }
    good
}

impl Noctura {
    /// Ia de la motor falsurile găsite de el, și cele care doar au pierdut cursa.
    pub fn learn_fakes(&mut self) {
        let Some(engine) = &self.torrents else {
            return;
        };
        let found = engine.fakes();
        self.add_fakes(found);
    }

    pub fn add_fakes(&mut self, found: Vec<String>) {
        let before = self.fakes.len();
        for hash in found {
            if !self.fakes.contains(&hash) {
                self.fakes.push(hash);
            }
        }
        if self.fakes.len() > before {
            save(&self.fakes);
            // Și din „Altă sursă”, unde lista e luată la pornirea filmului.
            if let Some(player) = &mut self.player {
                player.sources = without_fakes(&player.sources, &self.fakes);
            }
        }
    }

    /// Varianta din player e un fals știut.
    pub fn plays_fake(&self) -> bool {
        let Some(player) = &self.player else {
            return false;
        };
        match player.item.stream.as_ref().and_then(info_hash) {
            Some(hash) => self.fakes.contains(&hash),
            None => false,
        }
    }
}
