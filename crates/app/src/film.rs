//! Un film (sau serial) cu tot ce putem ști despre el: genurile Cinemeta, actorii,
//! regizorii, anul și nota IMDb. Vine din cataloagele bogate de la Cinemeta
//! (`rich_catalog.rs`), din filmele ecranului Filme (`film_pool.rs`) sau din
//! fereastra de detalii. E forma în care îl compară motorul de recomandări.

use gpui::SharedString;
use serde::{Deserialize, Serialize};

use crate::catalog::{Art, Card, Item, Origin};
use crate::found_cards::card_of;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Film {
    pub id: String,
    /// `movie` sau `series` din add-on-uri; `archive` pentru archive.org.
    pub kind: String,
    pub title: String,
    pub year: Option<u32>,
    pub poster: Option<String>,
    /// Numele Cinemeta, în engleză („Horror”, „Sci-Fi”).
    pub genres: Vec<String>,
    pub cast: Vec<String>,
    pub directors: Vec<String>,
    pub rating: Option<f32>,
}

impl Film {
    /// Completează ce lipsește cu ce știe `other` despre același titlu.
    pub fn fill(&mut self, other: &Film) {
        if self.genres.is_empty() {
            self.genres = other.genres.clone();
        }
        if self.cast.is_empty() {
            self.cast = other.cast.clone();
        }
        if self.directors.is_empty() {
            self.directors = other.directors.clone();
        }
        self.year = self.year.or(other.year);
        self.rating = self.rating.or(other.rating);
        if self.poster.is_none() {
            self.poster = other.poster.clone();
        }
    }
}

/// Cardul titlului, ca pe ecranele Filme și Seriale.
pub fn film_card(film: &Film) -> Card {
    if film.kind == "archive" {
        return card_of(&film.id, &film.title, film.year);
    }
    let poster = film.poster.clone().unwrap_or_default();
    let item = Item {
        id: film.id.clone().into(),
        name: film.title.clone().into(),
        art: Art::Poster(poster.into()),
        file: None,
        origin: Origin::Addon {
            kind: film.kind.clone().into(),
        },
        stream: None,
        episode: None,
    };
    let info = year_and_rating(film.year, film.rating);
    Card {
        item,
        info,
        watched: None,
        out_of_cache: false,
    }
}

/// „2010 · IMDb 7.8” sub titlul cardului; ce nu se știe lipsește.
pub fn year_and_rating(year: Option<u32>, rating: Option<f32>) -> SharedString {
    let mut parts = Vec::new();
    if let Some(year) = year {
        parts.push(year.to_string());
    }
    if let Some(rating) = rating {
        parts.push(format!("IMDb {rating:.1}"));
    }
    parts.join(" · ").into()
}
