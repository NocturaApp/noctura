//! Cât spune fiecare notă despre gust (`taste.rs`) și cât din semnal ia fiecare
//! fel de trăsătură. Separat de `profile.rs`, care le adună peste timp, ca regulile
//! să se citească pe o pagină și să se poată schimba fără restul.

use crate::taste::Note;

/// Un film oprit în primele minute e „lăsat” abia dacă nu s-a mai întors la el
/// atâtea zile; până atunci stă în „Continuă vizionarea” și e doar început.
const GRACE_DAYS: u64 = 7;

/// Cât spune o notă despre gust; negativ când omul a renunțat la film.
/// `now` e în secunde: spune dacă un film oprit devreme e lăsat sau doar început.
pub fn note_weight(note: &Note, now: u64) -> f32 {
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
        weight += watch_weight(note, now);
        // Un film pornit din nou e unul care i-a plăcut.
        weight += 0.5 * (note.plays - 1).min(3) as f32;
    }
    weight
}

fn watch_weight(note: &Note, now: u64) -> f32 {
    let left = now.saturating_sub(note.last) > GRACE_DAYS * 86_400;
    match note.reached {
        reached if reached >= 0.9 => 3.,
        reached if reached >= 0.5 => 2.,
        reached if reached >= 0.1 => 1.,
        // Pornit și oprit în primele minute, de mult: nu i-a plăcut.
        _ if note.seconds > 0. && left => -1.5,
        // Oprit de curând: poate doar a pus pauză și revine.
        _ if note.seconds > 0. => 0.5,
        // Pornit, dar fără poziție: torrentul n-a pornit sau e de dinainte de note.
        _ => 1.,
    }
}

/// Cât din semnal ia fiecare fel de trăsătură: regizorul și genul spun mult,
/// un actor dintr-o distribuție lungă sau un studio mai puțin.
pub fn share_of(key: &str) -> f32 {
    match key.split_once(':').map(|(kind, _)| kind) {
        Some("g") | Some("d") => 1.,
        Some("w") => 0.7,
        Some("c") | Some("p") => 0.6,
        Some("y") => 0.5,
        _ => 0.,
    }
}
