//! Partea din scor care ține de felul fișierului, după ce caută omul (`goal.rs`).
//! Pentru streaming câștigă fișierele ușoare și copiile WEB (`pick_weight.rs`);
//! pentru cea mai bună imagine, invers: mai mulți octeți pe minut înseamnă mai
//! multe detalii, iar un Blu-ray sau o copie HDR arată mai bine decât o copie WEB.

use crate::goal::Goal;
use crate::pick_hdr::is_hdr;
use crate::pick_text::{is_web, words};
use crate::pick_weight::{WEIGHT_MAX_POINTS, weight_points};

/// Bonusul unei copii WEB la streaming: cât să o pună înaintea unui Blu-ray de
/// mărime și seederi apropiați, dar nu cât să sară peste o treaptă de calitate.
const WEB_POINTS: u32 = 10;
/// La imagine: un Blu-ray sau un remux (discul copiat întreg) și o copie HDR.
const DISC_POINTS: u32 = 10;
const HDR_POINTS: u32 = 10;

pub fn kind_points(labels: &[String], size: Option<u64>, minutes: Option<u32>, goal: Goal) -> u32 {
    let light = weight_points(size, minutes);
    match goal {
        Goal::Streaming => light + web_points(labels),
        Goal::Picture => {
            let heavy = WEIGHT_MAX_POINTS as u32 - light;
            heavy + disc_points(labels) + hdr_points(labels)
        }
    }
}

fn web_points(labels: &[String]) -> u32 {
    match labels.iter().any(|label| is_web(label)) {
        true => WEB_POINTS,
        false => 0,
    }
}

fn disc_points(labels: &[String]) -> u32 {
    for label in labels {
        for word in words(label) {
            if matches!(
                word.as_str(),
                "bluray" | "remux" | "bdremux" | "bdrip" | "uhd"
            ) {
                return DISC_POINTS;
            }
        }
    }
    0
}

fn hdr_points(labels: &[String]) -> u32 {
    match is_hdr(labels) {
        true => HDR_POINTS,
        false => 0,
    }
}
