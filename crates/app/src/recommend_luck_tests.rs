//! Rândul „Recomandate pentru tine” trebuie să se schimbe la fiecare
//! reîmprospătare, și după multe 👍, iar un film apreciat nu se mai recomandă.

use crate::catalog::ROW_MOST;
use crate::film::Film;
use crate::profile::profile;
use crate::recommend::recommended;
use noctura_core::recommend_luck::add_luck;
use crate::taste::Taste;
use crate::taste_tests_util::{NOW, film, ids, pool_of, ready};
use crate::thumb::Thumb;

/// Zece filme de groază apreciate și 80 de recomandat: jumătate cu un regizor
/// apreciat (scor mai mare), jumătate doar cu genul.
fn liked_a_lot() -> (crate::film_pool::Pool, Taste) {
    let mut films = Vec::new();
    let mut taste = Taste::default();
    for i in 0..10 {
        films.push(ready(film(
            &format!("liked{i}"),
            &["Horror"],
            &[&format!("L{i}")],
        )));
        taste.rate(&format!("liked{i}"), "", Thumb::Up, NOW);
    }
    for i in 0..40 {
        films.push(ready(film(
            &format!("near{i}"),
            &["Horror"],
            &[&format!("L{}", i % 10)],
        )));
        films.push(ready(film(
            &format!("far{i}"),
            &["Horror"],
            &[&format!("X{i}")],
        )));
    }
    (pool_of(films), taste)
}

fn home_row(seed: u64) -> Vec<String> {
    let (pool, taste) = liked_a_lot();
    let profile = profile(&taste, &pool, NOW);
    let mut row = ids(&recommended(&pool, &profile, &taste, seed, NOW));
    row.truncate(ROW_MOST);
    row
}

#[test]
fn liked_films_teach_but_are_not_recommended_again() {
    let row = home_row(1);
    assert_eq!(row.len(), ROW_MOST);
    assert!(row.iter().all(|id| !id.starts_with("liked")));
}

#[test]
fn the_row_changes_between_refreshes_even_after_many_likes() {
    let first = home_row(1);
    let second = home_row(2);
    let same = first.iter().filter(|id| second.contains(id)).count();
    assert!(same <= ROW_MOST / 2, "{same} din {ROW_MOST} au rămas");
}

#[test]
fn luck_grows_with_the_distance_between_scores() {
    // Norocul e cât distanța dintre primul și ultimul (10). Cu un noroc fix
    // de 0.3, al doilea (cu 4 în urmă) n-ar fi trecut niciodată în față.
    let mut overtaken = false;
    for seed in 0..50 {
        let mut picks: Vec<(f32, Film)> = vec![
            (10., film("a", &[], &[])),
            (6., film("b", &[], &[])),
            (0., film("c", &[], &[])),
        ];
        add_luck(&mut picks, seed);
        overtaken |= picks[1].0 > picks[0].0;
    }
    assert!(overtaken);
}
