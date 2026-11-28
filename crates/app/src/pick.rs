//! Alegerea automată a celei mai bune variante (PLAN.md, secțiunea 4c, pașii 1-3),
//! ca funcție pură: aceleași variante dau mereu aceeași ordine, fără rețea.
//! Variantele se grupează după torrent, cele care nu se pot reda sau par false
//! ies, iar restul primesc un scor: întâi calitatea preferată, apoi seederii (cu
//! o limită, ca un număr umflat să nu câștige mereu), plus un mic bonus pentru
//! viteza văzută data trecută. Cursa dintre primii candidați e în `swell_race.rs`.

use std::cmp::Reverse;
use std::collections::HashMap;

use swell_addons::Play;

use crate::pick_filter::{absurd_size, is_bad_file, is_cam};
use crate::pick_group::{Candidate, group, info_hash};
use crate::pick_text::{quality, seeders, size};
use crate::versions::Version;

/// Calitatea aleasă când omul n-a spus alta; încă nu există o setare pentru ea.
pub const PREFERRED_QUALITY: u32 = 1080;
/// Peste atâția seederi nu mai contează câți sunt: numerele mari sunt des umflate.
const SEEDERS_CAP: u32 = 50;
/// Cât contăm pentru o sursă care nu spune seederii (de exemplu Public Domain Movies).
const SEEDERS_UNKNOWN: u32 = 5;
/// Viteza care dă bonusul întreg; peste ea nu mai contează.
const FAST: f64 = 5. * 1024. * 1024.;

/// Ce vrea omul și ce știm de data trecută.
#[derive(Default)]
pub struct Wanted {
    /// Înălțimea preferată, de obicei `PREFERRED_QUALITY`.
    pub quality: u32,
    /// Durata filmului, pentru mărimile absurde; `None` dacă nu se știe.
    pub minutes: Option<u32>,
    /// Viteza văzută de curând (octeți pe secundă), după infohash și după sursă.
    pub speed_by_hash: HashMap<String, f64>,
    pub speed_by_source: HashMap<String, f64>,
}

/// Candidații buni, cel mai bun primul; la scor egal rămâne ordinea add-on-urilor.
pub fn rank(versions: &[Version], wanted: &Wanted) -> Vec<Candidate> {
    let mut list = Vec::new();
    for mut candidate in group(versions) {
        if !acceptable(&candidate, wanted) {
            continue;
        }
        candidate.score = score(&candidate, wanted);
        list.push(candidate);
    }
    // Sortarea păstrează ordinea la egalitate; `Reverse` pune scorul mare primul.
    list.sort_by_key(|candidate| Reverse(candidate.score));
    list
}

fn acceptable(candidate: &Candidate, wanted: &Wanted) -> bool {
    if !candidate.version.playable() {
        return false;
    }
    let mut texts = candidate.labels.clone();
    if let Some(name) = file_name(&candidate.version) {
        texts.push(name);
    }
    for text in &texts {
        if is_cam(text) || is_bad_file(text) {
            return false;
        }
    }
    !absurd_size(first_size(&candidate.labels), wanted.minutes)
}

fn first_size(labels: &[String]) -> Option<u64> {
    for label in labels {
        if let Some(bytes) = size(label) {
            return Some(bytes);
        }
    }
    None
}

/// Numele fișierului dat de add-on sau linkul direct, pentru terminația lui.
fn file_name(version: &Version) -> Option<String> {
    match &version.play {
        Play::Torrent { filename, .. } => filename.clone(),
        Play::Url(url) => Some(url.clone()),
        Play::External(_) => None,
    }
}

fn score(candidate: &Candidate, wanted: &Wanted) -> u32 {
    let mut found_quality = None;
    let mut found_seeders = None;
    for label in &candidate.labels {
        found_quality = found_quality.or(quality(label));
        // Dintre sursele care dau același torrent, o credem pe cea mai generoasă.
        found_seeders = found_seeders.max(seeders(label));
    }
    let seeders = found_seeders.unwrap_or(SEEDERS_UNKNOWN).min(SEEDERS_CAP);
    quality_points(found_quality, wanted.quality) + seeders * 3 / 5 + speed_points(candidate, wanted)
}

/// 100 pentru calitatea preferată, mai puțin cu fiecare treaptă de distanță. Peste
/// preferată pierde puțin mai mult: un fișier mare pornește mai greu.
pub fn quality_points(found: Option<u32>, preferred: u32) -> u32 {
    let Some(found) = found else {
        return 40;
    };
    let steps = step_of(found).abs_diff(step_of(preferred));
    match (steps, found > preferred) {
        (0, _) => 100,
        (1, false) => 60,
        (1, true) => 55,
        (2, _) => 30,
        _ => 10,
    }
}

/// Treapta de calitate: 0 pentru 4K, 1 pentru 1080p și tot așa în jos.
fn step_of(height: u32) -> u32 {
    match height {
        1441.. => 0,
        901..=1440 => 1,
        577..=900 => 2,
        400..=576 => 3,
        _ => 4,
    }
}

/// Până la 10 puncte pentru viteza văzută: întâi la acest torrent, apoi la sursă.
fn speed_points(candidate: &Candidate, wanted: &Wanted) -> u32 {
    let mut speed = None;
    if let Some(hash) = info_hash(&candidate.version.play) {
        speed = wanted.speed_by_hash.get(&hash).copied();
    }
    for addon in &candidate.addons {
        if speed.is_none() {
            speed = wanted.speed_by_source.get(addon).copied();
        }
    }
    let speed = speed.unwrap_or(0.).clamp(0., FAST);
    (speed / FAST * 10.) as u32
}
