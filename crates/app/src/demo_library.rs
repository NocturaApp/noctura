//! Filmele de demonstrație, cu genul lor, pentru ecranele Filme și Lista mea
//! (încă fără sursă reală de genuri). Se deschid și se redau ca orice titlu de pe
//! Internet Archive, după identificatorul din `demo_torrents.rs`.

use crate::catalog::Card;
use crate::demo_torrents::{demo_item, item};

/// Un film din bibliotecă: cardul lui și genul după care se poate filtra.
pub struct Movie {
    pub card: Card,
    pub genre: &'static str,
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
        blender("Sintel", "2010 · 15 min"),
        blender("Big Buck Bunny", "2008 · 10 min"),
        blender("Cosmos Laundromat", "2015 · 12 min"),
        movie("Tears of Steel", "2012 · 12 min", "Science-fiction"),
        blender("Elephants Dream", "2006 · 11 min"),
        blender("Spring", "2019 · 8 min"),
        blender("Sprite Fright", "2021 · 10 min"),
        blender("Charge", "2022 · 4 min"),
        classic("Nosferatu", "1922 · 94 min", "Groază"),
        classic("Metropolis", "1927 · 153 min", "Science-fiction"),
        classic("The General", "1926 · 78 min", "Comedie"),
        classic("His Girl Friday", "1940 · 92 min", "Comedie"),
        classic(
            "Plan 9 from Outer Space",
            "1957 · 79 min",
            "Science-fiction",
        ),
        classic("Night of the Living Dead", "1968 · 96 min", "Groază"),
        classic("Charade", "1963 · 113 min", "Thriller"),
    ]
}

fn blender(name: &'static str, info: &'static str) -> Movie {
    movie(name, info, "Animație")
}

fn classic(name: &'static str, info: &'static str, genre: &'static str) -> Movie {
    movie(name, info, genre)
}

/// Poza și identificatorul vin din tabelul titlurilor alese (`demo_torrents.rs`).
fn movie(name: &'static str, info: &'static str, genre: &'static str) -> Movie {
    let item = match demo_item(name) {
        Some(item) => item,
        None => item(name, name),
    };
    let card = Card {
        item,
        info: info.into(),
        watched: None,
        out_of_cache: false,
    };
    Movie { card, genre }
}
