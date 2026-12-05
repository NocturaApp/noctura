//! Semnalele de pe profilul din 29 noiembrie 2026, cu notele adevărate: toate cele
//! cinci filme din „Continuă vizionarea” erau oprite la 2–8% și atinse în ultima zi.

use crate::because::because_shelves;
use noctura_core::note_weight::note_weight;
use crate::recommend_profile_tests::{GOOD, films, picks};
use crate::taste_tests_util::{archive, movie};
use crate::taste::{Note, Taste};
use crate::taste_tests_util::{DAY, NOW, ids, pool_of, watched};

/// `(id, deschis, pornit, cât din film, secunda, 👍)`, ca în `taste.json`.
const PAUSED: [(&str, u32, u32, f64, f64, bool); 5] = [
    ("reacher", 5, 5, 0.025, 79., false),
    ("sonic3", 3, 1, 0.066, 436., false),
    ("red_one", 3, 4, 0.077, 574., true),
    ("batman", 2, 2, 0.02, 206., false),
    ("home_alone", 2, 2, 0.038, 232., true),
];

fn paused(days_ago: u64) -> Taste {
    let mut taste = Taste::default();
    for (id, opened, plays, reached, seconds, liked) in PAUSED {
        taste.films.push(Note {
            id: id.to_string(),
            last: NOW - days_ago * DAY,
            opened,
            plays,
            reached,
            seconds,
            liked,
            ..Note::default()
        });
    }
    taste
}

#[test]
fn a_film_paused_yesterday_is_not_a_film_given_up() {
    let batman = |days_ago| paused(days_ago).films[3].clone();
    assert!(note_weight(&batman(1), NOW) > 0.);
    // Două săptămâni fără să revină: atunci da, l-a lăsat.
    assert!(note_weight(&batman(14), NOW) < 0.);
}

#[test]
fn the_real_continue_watching_profile_gets_the_good_row() {
    assert_eq!(picks(&paused(1)), GOOD);
}

#[test]
fn a_film_already_in_my_list_is_not_recommended_again() {
    let mut taste = paused(1);
    taste.films.push(Note {
        id: "lilo".to_string(),
        listed: true,
        ..Note::default()
    });
    let found = picks(&taste);
    assert!(!found.contains(&"lilo".to_string()), "{found:?}");
    assert!(found.contains(&"dunkirk".to_string()), "{found:?}");
}

#[test]
fn because_you_watched_red_one_skips_old_archive_films() {
    let mut all = films();
    for index in 0..4 {
        let id = format!("romp{index}");
        all.push(movie(
            &id,
            2023,
            &["Action", "Adventure", "Comedy"],
            Some(7.),
        ));
    }
    all.push(archive(
        "general2",
        1926,
        &["Action", "Adventure", "Comedy"],
    ));
    let pool = pool_of(all);
    let mut taste = Taste::default();
    watched(&mut taste, "red_one", 0.95);
    let shelves = because_shelves(&pool, &taste, 1, NOW);
    let found = ids(&shelves[0].cards);
    assert!(found.contains(&"sonic3".to_string()), "{found:?}");
    assert!(!found.contains(&"general".to_string()), "{found:?}");
    assert!(!found.contains(&"general2".to_string()), "{found:?}");
}
