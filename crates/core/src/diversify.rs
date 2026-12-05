//! Un rând de recomandări nu trebuie să fie douăzeci de filme cu același regizor
//! sau din aceeași serie. Alegem pe rând: de fiecare dată câștigă titlul cu cel
//! mai bun scor după ce scădem cât seamănă cu cele deja alese (metoda MMR,
//! „maximal marginal relevance”). Asemănarea se adună peste toate cele alese.

use std::collections::HashSet;

use crate::film::Film;
use crate::film_keys::keys;

/// Cât cântărește asemănarea față de scor; 0 ar fi doar scorul.
const SAMENESS: f32 = 0.6;
/// Doar cei mai buni intră în alegere; restul n-ar câștiga oricum.
const LOOKED_AT: usize = 200;

/// `picks` vin cu scorul lor; ies cel mult `most`, în ordinea aleasă.
pub fn diversified(mut picks: Vec<(f32, Film)>, most: usize) -> Vec<Film> {
    picks.sort_by(|a, b| b.0.total_cmp(&a.0));
    picks.truncate(LOOKED_AT);
    let top = picks.first().map(|pick| pick.0).unwrap_or(1.).max(0.01);
    let mut left: Vec<(f32, HashSet<String>, Film)> = Vec::new();
    for (score, film) in picks {
        let traits: HashSet<String> = keys(&film).into_iter().collect();
        left.push((score / top, traits, film));
    }
    let mut chosen: Vec<(HashSet<String>, Film)> = Vec::new();
    while chosen.len() < most && !left.is_empty() {
        let mut best = 0;
        let mut best_value = f32::MIN;
        for (index, (score, traits, _)) in left.iter().enumerate() {
            let value = score - SAMENESS * alike_chosen(traits, &chosen);
            if value > best_value {
                best = index;
                best_value = value;
            }
        }
        let (_, traits, film) = left.remove(best);
        chosen.push((traits, film));
    }
    chosen.into_iter().map(|(_, film)| film).collect()
}

/// Cât seamănă cu cele alese, adunat: al treilea film al aceluiași regizor
/// pierde mai mult decât al doilea. Regizorul și seria (cuvintele din titlu) leagă
/// mult, genul puțin, altfel orice rând de drame ar părea „la fel”.
fn alike_chosen(traits: &HashSet<String>, chosen: &[(HashSet<String>, Film)]) -> f32 {
    let mut sum = 0.;
    for (other, _) in chosen {
        let mut overlap: f32 = 0.;
        for key in traits.intersection(other) {
            overlap += weight_of(key);
        }
        sum += overlap.min(1.);
    }
    sum
}

fn weight_of(key: &str) -> f32 {
    match key.split_once(':').map(|(kind, _)| kind) {
        Some("d") => 0.5,
        Some("w") => 0.4,
        Some("c") | Some("p") => 0.15,
        Some("g") => 0.1,
        Some("y") => 0.05,
        _ => 0.,
    }
}
