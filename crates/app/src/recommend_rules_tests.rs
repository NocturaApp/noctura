//! Regulile din `recommend_rules.rs`, fiecare pe câte un film.

use crate::film::Film;
use crate::recommend_rules::{Rules, rules, year_of};
use crate::taste::{Note, Taste};
use crate::taste_tests_util::{NOW, film, pool_of, watched};

pub fn movie(id: &str, year: u32, genres: &[&str], rating: Option<f32>) -> Film {
    Film {
        year: Some(year),
        rating,
        poster: Some(format!("{id}.jpg")),
        ..film(id, genres, &[])
    }
}

pub fn archive(id: &str, year: u32, genres: &[&str]) -> Film {
    Film {
        kind: "archive".to_string(),
        year: Some(year),
        ..film(id, genres, &[])
    }
}

/// A văzut doar „Home Alone” (1990).
fn modern() -> Rules {
    let pool = pool_of(vec![movie("home_alone", 1990, &["Comedy"], Some(7.8))]);
    let mut taste = Taste::default();
    watched(&mut taste, "home_alone", 0.5);
    rules(&taste, &pool, year_of(NOW))
}

#[test]
fn the_year_comes_from_the_clock() {
    assert_eq!(year_of(NOW), 2027);
}

#[test]
fn a_new_film_passes_without_a_rating_an_older_one_does_not() {
    let rules = modern();
    assert!(rules.allow(&movie("new", 2026, &["Action"], None)));
    assert!(!rules.allow(&movie("weight", 2020, &["Drama"], None)));
}

#[test]
fn a_low_rating_or_a_missing_poster_keeps_it_out() {
    let rules = modern();
    assert!(!rules.allow(&movie("low", 2022, &["Action"], Some(5.4))));
    let no_poster = Film {
        poster: None,
        ..movie("blank", 2022, &["Action"], Some(7.))
    };
    assert!(!rules.allow(&no_poster));
}

#[test]
fn much_older_than_anything_watched_stays_out() {
    let rules = modern();
    assert!(rules.allow(&movie("seventies", 1978, &["Comedy"], Some(7.))));
    assert!(!rules.allow(&movie("hercules", 1960, &["Adventure"], Some(7.))));
}

#[test]
fn archive_needs_an_archive_film_actually_watched() {
    let general = archive("general", 1927, &["Comedy"]);
    let goat = archive("goat", 1921, &["Comedy"]);
    let pool = pool_of(vec![general]);
    let mut taste = Taste::default();
    // Doar deschis, din curiozitate: nu spune că-i plac filmele de atunci.
    taste.films.push(Note {
        id: "general".to_string(),
        opened: 2,
        ..Note::default()
    });
    assert!(!rules(&taste, &pool, 2027).allow(&goat));
    watched(&mut taste, "general", 0.95);
    assert!(rules(&taste, &pool, 2027).allow(&goat));
}

#[test]
fn an_era_picked_at_setup_opens_that_era() {
    let mut taste = Taste::default();
    taste.eras.push(1960);
    let rules = rules(&taste, &pool_of(Vec::new()), 2027);
    assert!(rules.allow(&movie("fifties", 1955, &["Drama"], Some(7.))));
    assert!(!rules.allow(&movie("thirties", 1935, &["Drama"], Some(7.))));
}
