//! Scorul unui candidat (PLAN.md, secțiunea 4c, pasul 3), din ce spun sursele,
//! fără nicio conexiune: calitatea preferată contează cel mai mult, seederii și
//! mărimea fișierului decid între variante de aceeași calitate (`pick_weight.rs`),
//! o copie WEB primește un bonus (e mică și arată bine), una dublată doar într-o
//! limbă străină pierde mult (`pick_audio.rs`), iar viteza văzută data trecută dă doar un mic bonus, ca o măsurătoare veche să
//! nu întreacă o treaptă de calitate.

use crate::pick::Wanted;
use crate::pick_audio::foreign_only;
use crate::pick_group::{Candidate, info_hash};
use crate::pick_hdr::dolby_vision_only;
use crate::pick_text::{is_web, quality, seeders, size};
use crate::pick_weight::{seeder_points, weight_points};

/// Bonusul unei copii WEB: cât să o pună înaintea unui Blu-ray de mărime și
/// seederi apropiați, dar nu cât să sară peste o treaptă de calitate.
const WEB_POINTS: u32 = 10;
/// Cât pierde o sursă doar cu sunet străin: mai mult decât o treaptă de calitate,
/// pentru că un film pe care nu-l înțelegi e mai rău decât unul în 720p.
const FOREIGN_PENALTY: u32 = 80;
/// Cât pierde o sursă Dolby Vision fără HDR (`pick_hdr.rs`): tot mai mult decât o
/// treaptă, pentru că un film cu fețe verzi e mai rău decât unul în 1080p.
const DOLBY_PENALTY: u32 = 80;
/// Viteza care dă bonusul întreg; peste ea nu mai contează.
const FAST: f64 = 5. * 1024. * 1024.;

pub fn score(candidate: &Candidate, wanted: &Wanted) -> u32 {
    let mut found_quality = None;
    let mut found_seeders = None;
    let mut found_size = None;
    let mut web = 0;
    for label in &candidate.labels {
        if is_web(label) {
            web = WEB_POINTS;
        }
        found_quality = found_quality.or(quality(label));
        found_size = found_size.or(size(label));
        // Dintre sursele care dau același torrent, o credem pe cea mai generoasă.
        found_seeders = found_seeders.max(seeders(label));
    }
    let points = quality_points(found_quality, wanted.quality)
        + seeder_points(found_seeders)
        + weight_points(found_size, wanted.minutes)
        + speed_points(candidate, wanted)
        + web;
    let mut points = points;
    if foreign_only(&candidate.labels, wanted.lang) {
        points = points.saturating_sub(FOREIGN_PENALTY);
    }
    if dolby_vision_only(&candidate.labels) {
        points = points.saturating_sub(DOLBY_PENALTY);
    }
    points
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
