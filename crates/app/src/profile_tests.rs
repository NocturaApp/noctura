//! Profilul: ce semnal trage cât și cum se stinge în timp.

use crate::note_weight::note_weight;
use crate::profile::{fade, profile};
use crate::rank::done;
use crate::taste::{Note, Taste};
use crate::taste_tests_util::{DAY, NOW, film, pool_of, watched};
use crate::thumb::Thumb;

#[test]
fn a_signal_counts_half_after_a_month() {
    assert_eq!(fade(NOW, NOW, 30.), 1.);
    assert!((fade(NOW, NOW - 30 * DAY, 30.) - 0.5).abs() < 0.001);
}

#[test]
fn finishing_beats_half_beats_leaving() {
    let note = |reached: f64| Note {
        plays: 1,
        reached,
        seconds: reached * 6000.,
        ..Note::default()
    };
    // Notele au `last` 0: atinse demult.
    assert!(note_weight(&note(0.95), NOW) > note_weight(&note(0.6), NOW));
    assert!(note_weight(&note(0.6), NOW) > 0.);
    assert!(note_weight(&note(0.03), NOW) < 0.);
}

#[test]
fn searches_and_first_run_picks_count_too() {
    let mut taste = Taste::default();
    taste.searched("Spider-Man", NOW);
    taste.genres.push("Western".to_string());
    let found = profile(&taste, &pool_of(Vec::new()), NOW);
    assert!(found.like("s:spider") > 0.);
    assert!(found.like("g:western") > 0.);
}

#[test]
fn the_director_of_a_finished_film_is_liked() {
    let pool = pool_of(vec![film("seen", &["Drama"], &["Ana Pop"])]);
    let mut taste = Taste::default();
    watched(&mut taste, "seen", 0.95);
    let found = profile(&taste, &pool, NOW);
    assert!(found.like("d:ana pop") > 2.);
    assert!(found.like("y:1990") == 0.);
}

#[test]
fn a_thumb_down_pulls_the_director_down_and_hides_the_film() {
    let pool = pool_of(vec![film("bad", &["Drama"], &["Ana Pop"])]);
    let mut taste = Taste::default();
    // Deschis de câteva ori, apoi 👎: respingerea bate curiozitatea.
    for _ in 0..3 {
        taste.opened("bad", "Bad", NOW);
    }
    taste.rate("bad", "Bad", Thumb::Down, NOW);
    let found = profile(&taste, &pool, NOW);
    assert!(found.like("d:ana pop") < 0.);
    assert!(done(taste.note_of("bad")));
}
