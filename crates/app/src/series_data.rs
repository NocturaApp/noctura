//! Datele demo ale ecranului Seriale: Flash Gordon, trei seriale de cinema din
//! domeniul public, fiecare cu capitolele lui. Doar titluri pentru care avem imagini.

use crate::theme::{ACCENT, SAFE};

/// Gri stins, pentru numerele capitolelor și notele fără importanță.
pub const TEXT_FAINT: u32 = 0x8A93AA;

/// O parte a serialului: un serial de cinema separat, ca un sezon.
pub struct Part {
    /// Eticheta din alegerea părții, ca „1936 · Flash Gordon”.
    pub label: &'static str,
    pub name: &'static str,
    pub year: &'static str,
    pub art: &'static str,
    pub chapters: usize,
    /// Titlurile găsite în TMDB sau Cinemeta; gol dacă nu le-am găsit.
    pub titles: &'static [&'static str],
}

pub const PARTS: [Part; 3] = [
    Part {
        label: "1936 · Flash Gordon",
        name: "Flash Gordon",
        year: "1936",
        art: "flash",
        chapters: 13,
        titles: &[
            "The Planet of Peril",
            "The Tunnel of Terror",
            "Captured by Shark Men",
            "Battling the Sea Beast",
            "The Destroying Ray",
            "Flaming Torture",
            "Shattering Doom",
            "Tournament of Death",
            "Fighting the Fire Dragon",
            "The Unseen Peril",
            "In the Claws of the Tigron",
            "Trapped in the Turret",
            "Rocketing to Earth",
        ],
    },
    Part {
        label: "1938 · Flash Gordon's Trip to Mars",
        name: "Flash Gordon's Trip to Mars",
        year: "1938",
        art: "flashmars",
        chapters: 15,
        titles: &[],
    },
    Part {
        label: "1940 · Flash Gordon Conquers the Universe",
        name: "Flash Gordon Conquers the Universe",
        year: "1940",
        art: "flashconq",
        chapters: 12,
        titles: &[],
    },
];

/// Cât s-a văzut dintr-un capitol și ce scrie sub titlul lui.
pub struct Watch {
    pub progress: f32,
    pub note: &'static str,
    pub color: u32,
}

/// Doar prima parte e începută: trei capitole văzute, al patrulea pe jumătate,
/// al cincilea descărcat dinainte, ca să pornească fără așteptare.
pub fn watch(part: usize, index: usize) -> Watch {
    if part != 0 {
        return faint(0., "Încă nu l-ai văzut");
    }
    match index {
        0..=2 => faint(1., "Văzut"),
        3 => Watch {
            progress: 0.6,
            note: "Rămas 8 min",
            color: ACCENT,
        },
        4 => Watch {
            progress: 0.,
            note: "Pregătit: începe instant",
            color: SAFE,
        },
        _ => faint(0., "Se descarcă doar când ajungi la el"),
    }
}

fn faint(progress: f32, note: &'static str) -> Watch {
    Watch {
        progress,
        note,
        color: TEXT_FAINT,
    }
}
