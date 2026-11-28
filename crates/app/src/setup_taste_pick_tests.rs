//! Alegerea filmelor de la „Ce-ți place?”: genurile filtrează, epocile doar ordonează,
//! cele bifate nu dispar.

use crate::film::Film;
use crate::setup_taste_pick::pick_films;

fn film(id: &str, year: u32, genres: &[&str]) -> Film {
    Film {
        id: id.to_string(),
        kind: "movie".to_string(),
        title: id.to_string(),
        year: Some(year),
        genres: genres.iter().map(|name| name.to_string()).collect(),
        ..Film::default()
    }
}

fn ids(films: &[Film]) -> Vec<&str> {
    films.iter().map(|film| film.id.as_str()).collect()
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| name.to_string()).collect()
}

fn films() -> Vec<Film> {
    vec![
        film("drama1", 2020, &["Drama"]),
        film("action1", 2021, &["Action"]),
        film("horror1", 1985, &["Horror"]),
        film("action2", 1990, &["Action", "Drama"]),
        film("horror2", 2022, &["Horror"]),
    ]
}

#[test]
fn without_genres_shows_the_popular_ones_in_order() {
    let picked = pick_films(&films(), &[], &[], &[]);
    assert_eq!(ids(&picked), ["drama1", "action1", "horror1", "action2", "horror2"]);
}

#[test]
fn genres_keep_only_their_films_taking_turns() {
    let picked = pick_films(&films(), &names(&["Action", "Horror"]), &[], &[]);
    assert_eq!(ids(&picked), ["action1", "horror1", "action2", "horror2"]);
}

#[test]
fn eras_move_their_films_first() {
    let picked = pick_films(&films(), &names(&["Action", "Horror"]), &[1980], &[]);
    assert_eq!(ids(&picked), ["horror1", "action1", "action2", "horror2"]);
}

#[test]
fn liked_films_stay_first_whatever_the_genres() {
    let picked = pick_films(&films(), &names(&["Horror"]), &[1980], &names(&["drama1"]));
    assert_eq!(ids(&picked), ["drama1", "horror1", "horror2"]);
}
