//! Cât de potrivit e un titlu pentru om. Trei bucăți, adunate:
//! - potrivirea cu profilul (`taste_match`): suma scorurilor trăsăturilor lui,
//!   împărțită la rădăcina numărului lor, ca un film cu zece actori să nu câștige
//!   doar pentru că are mulți; plus cuvintele căutate de curând;
//! - atracția (`appeal`): cele populare și cele cu notă IMDb mare primesc un avans;
//! - oboseala (`fatigue`): arătat la multe porniri și niciodată deschis.

use crate::film::Film;
use crate::film_keys::{keys, search_words};
use crate::profile::Profile;
use crate::taste::Note;

pub fn taste_match(film: &Film, profile: &Profile) -> f32 {
    let keys = keys(film);
    if keys.is_empty() {
        return 0.;
    }
    let mut sum = 0.;
    for key in &keys {
        sum += profile.like(key);
    }
    let mut searched = 0.;
    for word in search_words(film) {
        searched += profile.like(&format!("s:{word}"));
    }
    sum / (keys.len() as f32).sqrt() + searched
}

/// `order` e locul în lista de titluri (`film_pool.rs`), din `len`.
pub fn appeal(film: &Film, order: usize, len: usize) -> f32 {
    let popular = 0.4 * (1. - order as f32 / len.max(1) as f32);
    let rated = match film.rating {
        Some(rating) => ((rating - 6.5) * 0.2).clamp(-0.3, 0.5),
        None => 0.,
    };
    popular + rated
}

pub fn fatigue(note: Option<&Note>) -> f32 {
    let Some(note) = note else {
        return 0.;
    };
    // Primele două porniri nu contează: poate nici n-a ajuns să-l vadă.
    let ignored = note.shown as i64 - 3 * note.opened as i64 - 2;
    0.25 * ignored.max(0) as f32
}

/// Pornit deja (e în „Continuă vizionarea”, l-a văzut sau l-a lăsat) ori
/// respins cu 👎: oricum nu mai are ce căuta printre recomandări.
pub fn done(note: Option<&Note>) -> bool {
    note.is_some_and(|note| note.plays > 0 || note.disliked)
}

/// `done`, pus deja în „Lista mea” sau apreciat cu 👍: omul îl are sau îl știe
/// deja, deci nu mai e o recomandare. Un 👍 fără vizionare îi dă gusturile mai
/// departe (`note_weight.rs`), dar filmul însuși stătea altfel mereu primul,
/// fiindcă se potrivește perfect cu el însuși. Grila Filme folosește doar
/// `done`: acolo filmul trebuie să rămână.
pub fn known(note: Option<&Note>) -> bool {
    done(note) || note.is_some_and(|note| note.listed || note.liked)
}
