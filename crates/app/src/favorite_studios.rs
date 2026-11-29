//! Studiourile preferate ale omului: cheile `p:` cu scorul cel mai mare în profil
//! (`film_keys.rs`). Ca la actori (`favorite_actors.rs`), filmele lor se aduc
//! separat (`studio_films.rs`), fiindcă în cataloagele populare sunt puține.
//! Profilul ține doar numele; id-ul cerut la TMDB vine din studiourile aflate
//! pentru filmele văzute (`noctura_studios.rs`).

use std::collections::HashMap;

use crate::profile::Profile;
use crate::tmdb_studios::Studio;

/// Un film văzut până la capăt dă unui studio 1,8; trebuie mai mult de unul.
pub const LIKED_ENOUGH: f32 = 2.5;
/// Fiecare studio înseamnă vreo patruzeci de cereri la prima pornire.
const MOST: usize = 2;

/// `known`: studiourile după nume, cu litere mici, cum stau în profil.
pub fn favorite_studios(profile: &Profile, known: &HashMap<String, Studio>) -> Vec<Studio> {
    let mut liked: Vec<(f32, &str)> = Vec::new();
    for (key, like) in &profile.likes {
        let Some(name) = key.strip_prefix("p:") else {
            continue;
        };
        if *like >= LIKED_ENOUGH && known.contains_key(name) {
            liked.push((*like, name));
        }
    }
    // La scor egal, după nume: altfel ordinea din HashMap ar schimba alegerea.
    liked.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(b.1)));
    let mut studios = Vec::new();
    for (_, name) in liked.into_iter().take(MOST) {
        studios.push(known[name].clone());
    }
    studios
}
