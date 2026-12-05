//! Titlurile unui rând în ordinea omului: întâi ce i se potrivește, cu puțin
//! noroc, fără cele pornite deja. Și cât îi place un gen, pentru locul rândului
//! pe Acasă. Aceleași pe desktop și pe telefon.

use crate::film::Film;
use crate::jitter::jitter;
use crate::profile::Profile;
use crate::rank::{appeal, done, taste_match};
use crate::rows::ROW_ALL;
use crate::taste::Taste;

pub fn personal_order(films: &[Film], profile: &Profile, taste: &Taste, seed: u64) -> Vec<Film> {
    let mut scored: Vec<(f32, &Film)> = Vec::new();
    for (order, film) in films.iter().enumerate() {
        if done(taste.note_of(&film.id)) {
            continue;
        }
        let score = taste_match(film, profile) + appeal(film, order, films.len());
        scored.push((score + jitter(seed, &film.id), film));
    }
    scored.sort_by(|a, b| b.0.total_cmp(&a.0));
    scored
        .iter()
        .take(ROW_ALL)
        .map(|(_, film)| (*film).clone())
        .collect()
}

/// Cât îi place genul, față de genul cel mai plăcut: între -1 și 1.
pub fn genre_fit(profile: &Profile, genre: &str) -> f32 {
    let mut best: f32 = 0.;
    for (key, like) in &profile.likes {
        if key.starts_with("g:") {
            best = best.max(*like);
        }
    }
    if best <= 0. {
        return 0.;
    }
    let like = profile.like(&format!("g:{}", genre.to_lowercase()));
    (like / best).clamp(-1., 1.)
}
