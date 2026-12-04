//! Alegerea automată a celei mai bune variante (PLAN.md, secțiunea 4c, pașii 1-3),
//! ca funcție pură: aceleași variante dau mereu aceeași ordine, fără rețea.
//! Variantele se grupează după torrent, cele care nu se pot reda sau par false
//! ies, iar restul primesc un scor: întâi calitatea preferată, apoi seederii (cu
//! o limită, ca un număr umflat să nu câștige mereu), plus un mic bonus pentru
//! viteza văzută data trecută (`pick_score.rs`). Cursa dintre primii candidați e
//! în `noctura_race.rs`.

use std::cmp::Reverse;
use std::collections::HashMap;

use noctura_addons::Play;

use crate::goal::Goal;
use crate::lang::Lang;
use crate::pick_filter::{absurd_size, is_bad_file, is_cam};
use crate::pick_group::{Candidate, group};
use crate::pick_score::score;
use crate::pick_text::size;
use crate::versions::Version;

/// Ce vrea omul și ce știm de data trecută.
#[derive(Default)]
pub struct Wanted {
    /// Înălțimea preferată, din Setări sau „Automată” (`noctura_quality.rs`).
    pub quality: u32,
    /// Durata filmului, pentru mărimile absurde; `None` dacă nu se știe.
    pub minutes: Option<u32>,
    /// Câți octeți mai încap pe disc; o variantă mai mare n-ar porni (`NoSpace`).
    pub room: Option<u64>,
    /// Viteza văzută de curând (octeți pe secundă), după infohash și după sursă.
    pub speed_by_hash: HashMap<String, f64>,
    pub speed_by_source: HashMap<String, f64>,
    /// Limba aplicației: o sursă dublată doar în altă limbă pierde puncte.
    pub lang: Lang,
    /// Pornire ușoară sau cea mai bună imagine (`goal.rs`).
    pub goal: Goal,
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
    let size = first_size(&candidate.labels);
    let fits = match (size, wanted.room) {
        (Some(size), Some(room)) => size <= room,
        _ => true,
    };
    fits && !absurd_size(size, wanted.minutes)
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
