//! Toate filmele de demonstrație, cu genul lor, pentru ecranele Filme, Căutare
//! și Lista mea. Rândurile de pe Acasă sunt alegeri din aceeași listă.

use crate::catalog::Card;

/// Un film din bibliotecă: cardul lui și genul după care se poate filtra.
pub struct Movie {
    pub card: Card,
    pub genre: &'static str,
    /// De unde vine: „Blender Studio” sau „Domeniu public”.
    pub studio: &'static str,
}

/// Genurile, în ordinea filtrelor de pe ecranul Filme.
pub const GENRES: [&str; 6] = [
    "Toate",
    "Animație",
    "Science-fiction",
    "Groază",
    "Comedie",
    "Thriller",
];

pub fn movies() -> Vec<Movie> {
    vec![
        blender("Sintel", "2010 · 15 min", "sintel"),
        blender("Big Buck Bunny", "2008 · 10 min", "bunny"),
        blender("Cosmos Laundromat", "2015 · 12 min", "cosmos"),
        movie(
            "Tears of Steel",
            "2012 · 12 min",
            "tears",
            "Science-fiction",
            "Blender Studio",
        ),
        blender("Elephants Dream", "2006 · 11 min", "elephants"),
        blender("Spring", "2019 · 8 min", "spring"),
        blender("Sprite Fright", "2021 · 10 min", "sprite"),
        blender("Charge", "2022 · 4 min", "charge"),
        classic("Nosferatu", "1922 · 94 min", "nosferatu", "Groază"),
        classic(
            "Metropolis",
            "1927 · 153 min",
            "metropolis",
            "Science-fiction",
        ),
        classic("The General", "1926 · 78 min", "general", "Comedie"),
        classic("His Girl Friday", "1940 · 92 min", "friday", "Comedie"),
        classic(
            "Plan 9 from Outer Space",
            "1957 · 79 min",
            "plan9",
            "Science-fiction",
        ),
        classic(
            "Night of the Living Dead",
            "1968 · 96 min",
            "notld",
            "Groază",
        ),
        classic("Charade", "1963 · 113 min", "charade", "Thriller"),
    ]
}

/// Filmul cu numele dat, dacă există; „Lista mea” ține doar numele.
pub fn find(name: &str) -> Option<Movie> {
    movies().into_iter().find(|m| m.card.name == name)
}

fn blender(name: &'static str, info: &'static str, art: &'static str) -> Movie {
    movie(name, info, art, "Animație", "Blender Studio")
}

fn classic(
    name: &'static str,
    info: &'static str,
    art: &'static str,
    genre: &'static str,
) -> Movie {
    movie(name, info, art, genre, "Domeniu public")
}

fn movie(
    name: &'static str,
    info: &'static str,
    art: &'static str,
    genre: &'static str,
    studio: &'static str,
) -> Movie {
    let card = Card {
        name,
        info,
        art,
        progress: None,
        out_of_cache: false,
    };
    Movie {
        card,
        genre,
        studio,
    }
}
