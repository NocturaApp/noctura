//! Treptele de calitate a imaginii (4K, 1080p, 720p, 480p) și alegerea „Automată”.
//! Variantele de la add-on-uri spun înălțimea în fel și chip („2160p”, „4k”,
//! „UHD”); aici fiecare cade pe o treaptă, ca lista să se poată filtra după ea.
//!
//! „Automată” se uită la ecran și la discul liber: 4K doar pe un ecran care îl
//! arată și când încap cei 15–25 GB ai unui astfel de fișier; altfel 1080p. Cine
//! a ales cea mai bună imagine (`goal.rs`) primește 4K și pe un ecran de 1440p
//! sau Retina: micșorat, tot arată mai multe detalii decât un 1080p.

use noctura_torrent::GB;

use crate::goal::Goal;
use crate::lang::tr;

/// Treptele, de la cea mai mare. 0 înseamnă „nu spune”.
pub const STEPS: [u32; 4] = [2160, 1080, 720, 480];

/// Treapta unei înălțimi găsite în textul variantei.
pub fn step(height: Option<u32>) -> u32 {
    match height {
        Some(h) if h >= 1440 => 2160,
        Some(h) if h >= 900 => 1080,
        Some(h) if h >= 600 => 720,
        Some(_) => 480,
        None => 0,
    }
}

/// „4K”, „1080p” sau „Altele” (variantele care nu-și spun calitatea).
pub fn step_name(step: u32) -> String {
    match step {
        0 => tr("Altele").to_string(),
        2160 => "4K".to_string(),
        other => format!("{other}p"),
    }
}

/// `screen`: înălțimea ecranului în pixeli reali; `free`: octeți liberi pe disc.
pub fn auto_quality(screen: u32, free: Option<u64>, goal: Goal) -> u32 {
    let mut best = match (screen, goal) {
        (2000.., _) => 2160,
        (1440.., Goal::Picture) => 2160,
        (1000.., _) => 1080,
        _ => 720,
    };
    let free = free.unwrap_or(u64::MAX);
    if best > 1080 && free < 30 * GB {
        best = 1080;
    }
    // Un 1080p are 2–5 GB; cu mai puțin loc, 720p pornește mai sigur.
    if free < 6 * GB {
        best = best.min(720);
    }
    best
}
