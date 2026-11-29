//! Ce n-are voie în „Recomandate pentru tine”, oricât s-ar potrivi genurile.
//! Fără regulile astea rândul se umplea cu filme vechi de pe archive.org (fără
//! notă, fără afiș) doar pentru că erau tot „Aventură” sau „Comedie”:
//! - archive.org intră doar la cine chiar se uită la filme de acolo;
//! - un card fără afiș nu arată a recomandare;
//! - trebuie notă IMDb bună; fără notă trec doar filmele abia ieșite;
//! - nimic mult mai vechi decât cel mai vechi film văzut sau perioada aleasă.
//! Filmele vechi au rândurile lor (perioadele, archive.org); aici nu le căutăm.

use crate::film::Film;
use crate::film_pool::Pool;
use crate::note_weight::note_weight;
use crate::taste::{Note, Taste};

/// Sub nota asta filmul nu e o recomandare, oricât s-ar potrivi.
const MIN_RATING: f32 = 6.;
/// Cinemeta nu dă notă filmelor din anul ăsta și de anul trecut: încă n-au voturi.
const NEW_YEARS: u32 = 1;
/// Cu cât poate fi mai vechi decât cel mai vechi film care i-a plăcut.
const OLDER_BY: u32 = 15;

pub struct Rules {
    this_year: u32,
    /// Anul celui mai vechi film văzut cu plăcere (sau perioada aleasă).
    oldest: Option<u32>,
    /// A văzut cu plăcere măcar un film de pe archive.org.
    archive_fan: bool,
}

/// `now` e în secunde, ca peste tot în motor.
pub fn rules(taste: &Taste, pool: &Pool, now: u64) -> Rules {
    let mut oldest: Option<u32> = taste.eras.iter().copied().min();
    let mut archive_fan = false;
    for note in taste.films.iter().filter(|note| enjoyed(note, now)) {
        let Some(film) = taste.facts.get(&note.id).or(pool.get(&note.id)) else {
            continue;
        };
        archive_fan |= film.kind == "archive";
        if let Some(year) = film.year {
            oldest = Some(oldest.map_or(year, |known| known.min(year)));
        }
    }
    Rules {
        this_year: year_of(now),
        oldest,
        archive_fan,
    }
}

impl Rules {
    pub fn allow(&self, film: &Film) -> bool {
        if film.kind == "archive" {
            return self.archive_fan && !self.too_old(film);
        }
        let poster = film
            .poster
            .as_ref()
            .is_some_and(|poster| !poster.is_empty());
        poster && self.rated_well(film) && !self.too_old(film)
    }

    fn rated_well(&self, film: &Film) -> bool {
        match (film.rating, film.year) {
            (Some(rating), _) => rating >= MIN_RATING,
            (None, Some(year)) => year + NEW_YEARS >= self.this_year,
            (None, None) => false,
        }
    }

    fn too_old(&self, film: &Film) -> bool {
        match (film.year, self.oldest) {
            (Some(year), Some(oldest)) => year + OLDER_BY < oldest,
            _ => false,
        }
    }
}

/// Doar ce a ales el spune ceva despre perioadă: pornit și nelăsat, 👍 sau
/// „Lista mea”. Un film doar deschis din curiozitate nu aduce tot deceniul.
fn enjoyed(note: &Note, now: u64) -> bool {
    let kept = note.plays > 0 && note_weight(note, now) > 0.;
    !note.disliked && (kept || note.liked || note.listed)
}

/// Anul de acum din secunde; un an are în medie 365,2425 zile.
pub fn year_of(secs: u64) -> u32 {
    1970 + (secs / 31_556_952) as u32
}
