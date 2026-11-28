//! Ce filme arată pasul „Ce-ți place?”. Fără genuri alese, cele mai populare; cu
//! genuri, doar filme din ele, luate pe rând din fiecare, ca niciun gen ales să nu
//! rămână fără loc. Cele deja bifate stau mereu primele, ca o bifă să nu dispară
//! când omul schimbă genurile. Epocile doar le aduc pe ale lor în față: cataloagele
//! Cinemeta sunt mai ales filme noi, deci un filtru strict ar lăsa grila goală.

use crate::film::Film;

/// Destule cât să găsească omul ceva cunoscut, nu cât să-l obosească.
pub const SHOWN: usize = 24;

/// `films`: tot ce știm, cele mai populare primele. `liked`: id-urile bifate.
pub fn pick_films(films: &[Film], genres: &[String], eras: &[u32], liked: &[String]) -> Vec<Film> {
    let mut picked: Vec<Film> = Vec::new();
    for film in films {
        if liked.contains(&film.id) && !has(&picked, film) {
            picked.push(film.clone());
        }
    }
    let first_free = picked.len();
    match genres.is_empty() {
        true => add_popular(&mut picked, films),
        false => add_by_genre(&mut picked, films, genres),
    }
    // Cele din epocile alese urcă înaintea celorlalte, fără să treacă de cele bifate.
    picked[first_free..].sort_by_key(|film| !in_eras(film, eras));
    picked
}

fn add_popular(picked: &mut Vec<Film>, films: &[Film]) {
    for film in films {
        if picked.len() < SHOWN && !has(picked, film) {
            picked.push(film.clone());
        }
    }
}

/// Câte un film din fiecare gen ales, pe rând, până se umple grila.
fn add_by_genre(picked: &mut Vec<Film>, films: &[Film], genres: &[String]) {
    let mut lists: Vec<Vec<&Film>> = Vec::new();
    for genre in genres {
        lists.push(films.iter().filter(|film| film.genres.contains(genre)).collect());
    }
    let mut round = 0;
    let longest = lists.iter().map(|list| list.len()).max().unwrap_or(0);
    while picked.len() < SHOWN && round < longest {
        for list in &lists {
            if let Some(film) = list.get(round) {
                if picked.len() < SHOWN && !has(picked, film) {
                    picked.push((*film).clone());
                }
            }
        }
        round += 1;
    }
}

fn has(picked: &[Film], film: &Film) -> bool {
    picked.iter().any(|known| known.id == film.id)
}

fn in_eras(film: &Film, eras: &[u32]) -> bool {
    match film.year {
        Some(year) => eras.contains(&(year / 10 * 10)),
        None => false,
    }
}
