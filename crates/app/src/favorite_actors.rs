//! Actorii preferați ai omului: cei cu scorul cel mai mare în profil (cheile `c:`
//! din `film_keys.rs`). Cataloagele populare au rar mai mult de un film-două cu
//! fiecare, așa că filmele lor se aduc separat (`actor_films.rs`).

use crate::profile::Profile;

/// Cât trebuie să-i placă actorul: ca la rândurile „Cu X” (`people_rows.rs`).
const LIKED_ENOUGH: f32 = 1.;
/// Fiecare actor e o cerere la Cinemeta; trei ajung ca să se simtă.
const MOST: usize = 3;

/// Numele cu litere mici, cum stau în profil, cel mai plăcut primul.
pub fn favorite_actors(profile: &Profile) -> Vec<String> {
    let mut actors: Vec<(f32, &str)> = Vec::new();
    for (key, like) in &profile.likes {
        let Some(name) = key.strip_prefix("c:") else {
            continue;
        };
        if *like >= LIKED_ENOUGH {
            actors.push((*like, name));
        }
    }
    // La scor egal, după nume: altfel ordinea din HashMap ar schimba alegerea.
    actors.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(b.1)));
    let mut names = Vec::new();
    for (_, name) in actors.into_iter().take(MOST) {
        names.push(name.to_string());
    }
    names
}
