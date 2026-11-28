//! Teste pentru filtrul „Copii”: ce genuri trec, că titlurile de pe archive.org
//! lipsesc, că rândurile goale pleacă și că planul cere doar categorii potrivite.

use std::collections::HashMap;

use crate::catalog::Shelf;
use crate::discover_fetch::FoundRow;
use crate::film::{Film, film_card};
use crate::home_order::Row;
use crate::kids::{WANTED, film_ok, genres_ok, kids_ids, kids_rows};
use crate::kids_plan::{kids_genre, kids_plan};

fn film(id: &str, kind: &str, genres: &[&str]) -> Film {
    Film {
        id: id.to_string(),
        kind: kind.to_string(),
        title: id.to_string(),
        genres: names(genres),
        ..Film::default()
    }
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| name.to_string()).collect()
}

#[test]
fn only_animation_or_family_without_dark_genres() {
    assert!(genres_ok(&names(&["Animation", "Comedy"])));
    assert!(genres_ok(&names(&["family", "Adventure"])));
    assert!(!genres_ok(&names(&["Comedy"])));
    assert!(!genres_ok(&names(&[])));
    for dark in ["Horror", "Thriller", "Crime", "War"] {
        assert!(!genres_ok(&names(&["Animation", dark])), "{dark}");
    }
}

#[test]
fn archive_titles_are_left_out() {
    assert!(film_ok(&film("tt1", "movie", &["Animation"])));
    assert!(film_ok(&film("tt2", "series", &["Family"])));
    assert!(!film_ok(&film("cartoon", "archive", &["Animation"])));
}

#[test]
fn allowed_ids_come_from_rows_and_facts() {
    let films = vec![
        film("tt1", "movie", &["Animation"]),
        film("tt2", "movie", &["Animation", "Horror"]),
    ];
    let row = FoundRow {
        ask: kids_plan()[0].clone(),
        films,
    };
    let mut facts = HashMap::new();
    facts.insert("tt3".to_string(), film("tt3", "movie", &["Family"]));
    facts.insert("tt4".to_string(), film("tt4", "movie", &["Drama"]));
    let ids = kids_ids(&[row], &facts);
    assert!(ids.contains("tt1") && ids.contains("tt3"));
    assert!(!ids.contains("tt2") && !ids.contains("tt4"));
}

fn row(name: &str, ids: &[&str]) -> Row {
    let mut cards = Vec::new();
    for id in ids {
        cards.push(film_card(&film(id, "movie", &[])));
    }
    let shelf = Shelf {
        name: name.to_string().into(),
        cards,
    };
    Row { shelf, weight: 1. }
}

#[test]
fn rows_keep_only_allowed_titles() {
    let mut facts = HashMap::new();
    facts.insert("tt1".to_string(), film("tt1", "movie", &["Animation"]));
    let allowed = kids_ids(&[], &facts);
    let mut rows = vec![row("Animație", &["tt1", "tt9"]), row("Groază", &["tt9"])];
    kids_rows(&mut rows, &allowed);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].shelf.cards.len(), 1);
    assert_eq!(rows[0].shelf.cards[0].item.id.as_ref(), "tt1");
}

#[test]
fn plan_asks_only_for_kids_categories() {
    let asks = kids_plan();
    assert!(asks.iter().all(|ask| WANTED.contains(&ask.genre.as_str())));
    assert!(asks.iter().any(|ask| ask.kind == "series"));
    assert!(asks.iter().any(|ask| ask.kind == "movie"));
    assert!(kids_genre("Family") && !kids_genre("Horror"));
}
