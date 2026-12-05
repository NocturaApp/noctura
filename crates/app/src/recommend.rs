//! „Recomandate pentru tine” ca rând de carduri. Alegerea filmelor e în
//! `noctura_core::recommend`, aceeași pe telefon; aici doar le facem carduri.

use crate::catalog::Card;
use crate::film::film_card;
use crate::film_pool::Pool;
use crate::profile::Profile;
use crate::taste::Taste;

pub fn recommended(pool: &Pool, profile: &Profile, taste: &Taste, seed: u64, now: u64) -> Vec<Card> {
    let films = noctura_core::recommend::recommended(pool, profile, taste, seed, now);
    films.iter().map(film_card).collect()
}
