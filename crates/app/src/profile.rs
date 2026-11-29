//! Profilul de gust: un scor pentru fiecare trăsătură (`film_keys.rs`), adunat din
//! tot ce a făcut omul (`taste.rs`). Un film văzut până la capăt trage mult, unul
//! lăsat după câteva minute trage în jos, „Lista mea” și detaliile deschise trag
//! puțin. Totul se stinge în timp: după `HALF_LIFE` zile un semnal contează pe
//! jumătate, ca profilul să urmeze gustul de acum, nu pe cel de anul trecut.

use std::collections::HashMap;

use crate::film_keys::{keys, words};
use crate::film_pool::Pool;
use crate::note_weight::{note_weight, share_of};
use crate::taste::Taste;

pub const HALF_LIFE: f32 = 30.;
/// Căutările spun ce vrea omul acum; se sting mai repede.
const SEARCH_HALF_LIFE_DAYS: f32 = 14.;
/// Ce a ales la prima pornire: cât un film văzut până la jumătate, și nu se stinge.
const PICKED: f32 = 2.;

#[derive(Default)]
pub struct Profile {
    pub likes: HashMap<String, f32>,
}

impl Profile {
    pub fn like(&self, key: &str) -> f32 {
        self.likes.get(key).copied().unwrap_or(0.)
    }

    pub fn is_empty(&self) -> bool {
        self.likes.values().all(|like| *like <= 0.)
    }

    fn add(&mut self, key: String, amount: f32) {
        *self.likes.entry(key).or_default() += amount;
    }
}

pub fn profile(taste: &Taste, pool: &Pool, now: u64) -> Profile {
    let mut profile = Profile::default();
    for note in &taste.films {
        let weight = note_weight(note, now) * fade(now, note.last, HALF_LIFE);
        let film = taste.facts.get(&note.id).or(pool.get(&note.id));
        let (true, Some(film)) = (weight != 0., film) else {
            continue;
        };
        for key in keys(film) {
            let share = share_of(&key);
            profile.add(key, weight * share);
        }
    }
    for search in &taste.searches {
        let weight = fade(now, search.at, SEARCH_HALF_LIFE_DAYS);
        for word in words(&search.text) {
            profile.add(format!("s:{word}"), weight);
        }
    }
    for genre in &taste.genres {
        profile.add(format!("g:{}", genre.to_lowercase()), PICKED);
    }
    for era in &taste.eras {
        profile.add(format!("y:{era}"), PICKED);
    }
    profile
}

/// 1 acum, 0.5 după `half_life` zile, 0.25 după de două ori atât.
pub fn fade(now: u64, then: u64, half_life: f32) -> f32 {
    let days = now.saturating_sub(then) as f32 / 86_400.;
    0.5_f32.powf(days / half_life)
}
