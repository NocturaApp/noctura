//! „Recomandate pentru tine”: genurile filmelor văzute aleg filmele nevăzute.

use crate::home_rows::RowItem;
use crate::movies_disk::AddonMovie;
use crate::movies_list::MoviesState;
use crate::recommend::recommended;

fn movie(id: &str, genres: &[&str]) -> AddonMovie {
    let mut list = Vec::new();
    for genre in genres {
        list.push(genre.to_string());
    }
    AddonMovie {
        id: id.into(),
        title: id.into(),
        year: None,
        poster: None,
        genres: list,
    }
}

fn state() -> MoviesState {
    let mut state = MoviesState::default();
    let addons = &mut state.found.addons;
    addons.push(movie("comedy1", &["comedy"]));
    addons.push(movie("horror1", &["horror"]));
    addons.push(movie("both", &["horror", "thriller"]));
    addons.push(movie("seen", &["horror", "thriller"]));
    let row = RowItem {
        id: "old-horror".into(),
        title: "old-horror".into(),
        year: None,
    };
    state.found.archive.insert("horror".into(), vec![row]);
    state
}

fn ids(seen: &[&str]) -> Vec<String> {
    let mut list = Vec::new();
    for id in seen {
        list.push(id.to_string());
    }
    let mut found = Vec::new();
    for card in recommended(&state(), &list) {
        found.push(card.item.id.to_string());
    }
    found
}

#[test]
fn nothing_seen_means_no_row() {
    assert!(ids(&[]).is_empty());
}

#[test]
fn unseen_films_of_the_seen_genres_come_first() {
    // „seen” e horror și thriller: „both” le are pe amândouă, deci e primul.
    assert_eq!(ids(&["seen"]), ["both", "horror1"]);
}

#[test]
fn archive_films_need_the_genre_list() {
    let mut state = state();
    state.genres = Vec::new();
    // Fără definițiile genurilor, filmele de pe archive.org nu sunt candidați.
    let seen = vec!["horror1".to_string()];
    let found = recommended(&state, &seen);
    assert_eq!(found.len(), 2);
}
