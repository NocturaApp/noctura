//! Categoriile cerute de la Cinemeta pentru profilul „Copii”, în locul celor din
//! `discover_plan.rs`: doar Animation și Family, filme și seriale, populare și
//! cele mai bine cotate. Așa pe Acasă, Filme și Seriale apar doar categorii
//! potrivite; titlurile lor trec oricum și prin filtrul din `kids.rs`.

use crate::discover_plan::{Ask, Shape};
use crate::genre_names::genre_title;
use crate::home_rows::RowTitle;
use crate::kids::WANTED;

pub fn kids_plan() -> Vec<Ask> {
    let mut asks = Vec::new();
    for genre in WANTED {
        let name = genre_title(genre);
        asks.push(kids_ask("movie", "top", genre, name.clone(), Shape::Genre));
        let best = RowTitle {
            ro: format!("Cele mai apreciate: {}", name.ro),
            en: format!("Top rated: {}", name.en),
        };
        asks.push(kids_ask("movie", "imdbRating", genre, best, Shape::Best));
        let series = RowTitle {
            ro: format!("Seriale: {}", name.ro),
            en: format!("{} series", name.en),
        };
        asks.push(kids_ask("series", "top", genre, series, Shape::Series));
    }
    asks
}

/// O categorie adusă pentru alt profil (cererea pleacase înainte de schimbare)
/// nu intră la copii.
pub fn kids_genre(genre: &str) -> bool {
    WANTED.contains(&genre)
}

fn kids_ask(
    kind: &'static str,
    catalog: &'static str,
    genre: &str,
    title: RowTitle,
    shape: Shape,
) -> Ask {
    Ask {
        kind,
        catalog,
        genre: genre.to_string(),
        title,
        shape,
    }
}
