//! Genurile cataloagelor Cinemeta, cu numele lor în română și în engleză. Cinemeta
//! le știe doar în engleză („Sci-Fi”); pe Acasă apar ca rânduri („Science-fiction”)
//! și la prima pornire, unde omul își alege genurile (`setup_taste.rs`).

use crate::home_rows::RowTitle;

/// (numele Cinemeta, română, engleză), pentru filme și pentru seriale.
pub const GENRES: [(&str, &str, &str); 19] = [
    ("Action", "Acțiune", "Action"),
    ("Adventure", "Aventură", "Adventure"),
    ("Animation", "Animație", "Animation"),
    ("Biography", "Biografii", "Biographies"),
    ("Comedy", "Comedie", "Comedy"),
    ("Crime", "Polițiste", "Crime"),
    ("Documentary", "Documentare", "Documentaries"),
    ("Drama", "Dramă", "Drama"),
    ("Family", "Pentru toată familia", "Family"),
    ("Fantasy", "Fantasy", "Fantasy"),
    ("History", "Istorie", "History"),
    ("Horror", "Groază", "Horror"),
    ("Mystery", "Mister", "Mystery"),
    ("Romance", "Romantice", "Romance"),
    ("Sci-Fi", "Science-fiction", "Science fiction"),
    ("Sport", "Sport", "Sports"),
    ("Thriller", "Thriller", "Thriller"),
    ("War", "Război", "War"),
    ("Western", "Western", "Western"),
];

/// Numele genului în ambele limbi; un gen necunoscut rămâne cum l-a scris Cinemeta.
pub fn genre_title(name: &str) -> RowTitle {
    for (cinemeta, ro, en) in GENRES {
        if cinemeta == name {
            return RowTitle {
                ro: ro.to_string(),
                en: en.to_string(),
            };
        }
    }
    RowTitle {
        ro: name.to_string(),
        en: name.to_string(),
    }
}
