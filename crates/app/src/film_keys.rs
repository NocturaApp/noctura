//! Trăsăturile unui film ca chei de text, ca toate să se poată număra la fel:
//! `g:horror` (gen), `c:tom hanks` (actor), `d:christopher nolan` (regizor),
//! `y:1990` (deceniu), `w:spider` (cuvânt din titlu, care prinde seriile de
//! filme: „Spider-Man”, „Harry Potter”) și `p:pixar` (studioul, de la TMDB).
//! Profilul (`profile.rs`) ține câte un scor pentru fiecare cheie.

use crate::film::Film;

/// Primii actori din listă sunt cei principali; restul spun prea puțin.
const CAST_MOST: usize = 4;
/// TMDB pune întâi studiourile principale; coproducătorii de la coadă spun puțin.
const STUDIOS_MOST: usize = 3;

/// Cuvinte care apar în prea multe titluri ca să lege două filme între ele.
const COMMON: [&str; 24] = [
    "the", "and", "of", "a", "an", "in", "on", "to", "for", "part", "with", "from", "de", "la",
    "si", "și", "din", "cu", "un", "pe", "iii", "vol", "movie", "film",
];

pub fn keys(film: &Film) -> Vec<String> {
    let mut keys = Vec::new();
    for genre in &film.genres {
        keys.push(format!("g:{}", genre.to_lowercase()));
    }
    for name in film.cast.iter().take(CAST_MOST) {
        keys.push(format!("c:{}", name.to_lowercase()));
    }
    for name in &film.directors {
        keys.push(format!("d:{}", name.to_lowercase()));
    }
    for name in film.studios.iter().take(STUDIOS_MOST) {
        keys.push(format!("p:{}", name.to_lowercase()));
    }
    if let Some(year) = film.year {
        keys.push(format!("y:{}", year / 10 * 10));
    }
    for word in words(&film.title) {
        keys.push(format!("w:{word}"));
    }
    keys
}

/// Cuvintele unui text, mici, fără cele prea scurte, numere și cuvinte comune.
pub fn words(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let lower = text.to_lowercase();
    for word in lower.split(|letter: char| !letter.is_alphanumeric()) {
        let short = word.chars().count() < 3;
        let number = word.chars().all(|letter| letter.is_ascii_digit());
        if short || number || COMMON.contains(&word) {
            continue;
        }
        if !found.iter().any(|known| known == word) {
            found.push(word.to_string());
        }
    }
    found
}

/// Cuvintele după care l-ar fi putut căuta omul: titlul, actorii, regizorii.
pub fn search_words(film: &Film) -> Vec<String> {
    let mut found = words(&film.title);
    for name in film.cast.iter().take(CAST_MOST).chain(&film.directors) {
        found.extend(words(name));
    }
    found
}
