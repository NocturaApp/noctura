//! Ce categorii se cer de la Cinemeta: cele plăcute și altele, mereu altele.

use std::collections::HashSet;

use crate::discover_plan::{Shape, plan};
use crate::profile::Profile;

fn genres(profile: &Profile, seed: u64) -> Vec<String> {
    let mut found = Vec::new();
    for ask in plan(profile, seed, 2026) {
        if ask.shape == Shape::Genre {
            found.push(ask.genre);
        }
    }
    found
}

#[test]
fn liked_genres_are_always_asked() {
    let mut profile = Profile::default();
    profile.likes.insert("g:horror".to_string(), 3.);
    for seed in 0..10 {
        assert_eq!(genres(&profile, seed)[0], "Horror");
    }
}

#[test]
fn other_launches_ask_other_genres() {
    let profile = Profile::default();
    let mut seen = HashSet::new();
    for seed in 0..10 {
        seen.extend(genres(&profile, seed));
    }
    // 8 genuri pe pornire, dar în 10 porniri apar aproape toate cele 19.
    assert!(seen.len() > 14, "{seen:?}");
}

#[test]
fn new_films_of_the_year_are_asked() {
    let asks = plan(&Profile::default(), 1, 2026);
    assert!(
        asks.iter()
            .any(|ask| ask.shape == Shape::New && ask.genre == "2026")
    );
    assert_eq!(asks.iter().filter(|ask| ask.kind == "series").count(), 3);
}
