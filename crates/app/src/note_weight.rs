//! Cât spune fiecare notă despre gust (`taste.rs`) și cât din semnal ia fiecare
//! fel de trăsătură. Separat de `profile.rs`, care le adună peste timp, ca regulile
//! să se citească pe o pagină și să se poată schimba fără restul.

use crate::taste::Note;

/// Cât spune o notă despre gust; negativ când omul a renunțat la film.
pub fn note_weight(note: &Note) -> f32 {
    let mut weight = 0.25 * note.opened.min(4) as f32;
    if note.listed {
        weight += 1.5;
    }
    if note.unlisted {
        weight -= 0.5;
    }
    if note.liked {
        weight += 3.;
    }
    // Un 👎 bate orice altceva: l-a deschis sau pornit, dar a spus clar că nu-i place.
    if note.disliked {
        weight -= 4.;
    }
    if note.plays > 0 {
        weight += watch_weight(note);
        // Un film pornit din nou e unul care i-a plăcut.
        weight += 0.5 * (note.plays - 1).min(3) as f32;
    }
    weight
}

fn watch_weight(note: &Note) -> f32 {
    match note.reached {
        reached if reached >= 0.9 => 3.,
        reached if reached >= 0.5 => 2.,
        reached if reached >= 0.1 => 1.,
        // Pornit și oprit în primele minute: nu i-a plăcut.
        _ if note.seconds > 0. => -1.5,
        // Pornit, dar fără poziție: torrentul n-a pornit sau e de dinainte de note.
        _ => 1.,
    }
}

/// Cât din semnal ia fiecare fel de trăsătură: regizorul și genul spun mult,
/// un actor dintr-o distribuție lungă mai puțin.
pub fn share_of(key: &str) -> f32 {
    match key.split_once(':').map(|(kind, _)| kind) {
        Some("g") | Some("d") => 1.,
        Some("w") => 0.7,
        Some("c") => 0.6,
        Some("y") => 0.5,
        _ => 0.,
    }
}
