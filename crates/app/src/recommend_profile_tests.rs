//! „Recomandate pentru tine” pe profiluri adevărate. Primul e cel din capturile de
//! pe 29 noiembrie 2026: Reacher, The Batman, Sonic 3, Red One și Home Alone,
//! dar rândul arăta și filme din anii '20–'60 de pe archive.org, fără notă.

use crate::film::Film;
use crate::profile::profile;
use crate::recommend::recommended;
use crate::recommend_rules_tests::{archive, movie};
use crate::taste::Taste;
use crate::taste_tests_util::{NOW, ids, pool_of, watched};

pub const SEEN: [&str; 5] = ["reacher", "batman", "sonic3", "red_one", "home_alone"];
pub const GOOD: [&str; 6] = [
    "dunkirk",
    "home_alone2",
    "lilo",
    "mangusta",
    "mockingjay2",
    "warrior_kid",
];

pub fn films() -> Vec<Film> {
    let mut reacher = movie("reacher", 2022, &["Action", "Crime", "Drama"], Some(8.));
    reacher.kind = "series".to_string();
    vec![
        reacher,
        movie(
            "batman",
            2022,
            &["Crime", "Mystery", "Adventure"],
            Some(7.8),
        ),
        movie(
            "sonic3",
            2024,
            &["Action", "Adventure", "Comedy"],
            Some(6.9),
        ),
        movie(
            "red_one",
            2024,
            &["Action", "Adventure", "Comedy"],
            Some(6.2),
        ),
        movie("home_alone", 1990, &["Comedy", "Family"], Some(7.8)),
        movie("lilo", 2025, &["Family", "Comedy", "Adventure"], Some(6.7)),
        movie("warrior_kid", 2026, &["Family", "Action"], None),
        movie(
            "mockingjay2",
            2015,
            &["Action", "Adventure", "Sci-Fi"],
            Some(6.6),
        ),
        movie("home_alone2", 1992, &["Comedy", "Family"], Some(6.9)),
        movie("dunkirk", 2017, &["Action", "Drama"], Some(7.8)),
        movie("mangusta", 2026, &["Action"], None),
        movie("hercules", 1960, &["Adventure", "Fantasy"], Some(5.6)),
        movie("ben_hur", 1959, &["Adventure", "Drama"], Some(8.1)),
        movie("the_weight", 2020, &["Drama", "Crime"], None),
        archive("goat", 1921, &["Comedy"]),
        archive("atlantic_flight", 1937, &["Adventure"]),
        archive("ghost_train", 1941, &["Comedy"]),
        archive("jungle_book", 1942, &["Adventure"]),
        archive("star_wreck", 2005, &["Comedy", "Sci-Fi"]),
        archive("general", 1927, &["Action", "Adventure", "Comedy"]),
    ]
}

pub fn picks(taste: &Taste) -> Vec<String> {
    let pool = pool_of(films());
    let profile = profile(taste, &pool, NOW);
    let mut found = ids(&recommended(&pool, &profile, taste, 1, NOW));
    found.sort();
    found
}

#[test]
fn modern_family_action_gets_only_modern_rated_films() {
    let mut taste = Taste::default();
    for id in SEEN {
        watched(&mut taste, id, 0.5);
    }
    assert_eq!(picks(&taste), GOOD);
}

#[test]
fn whoever_watches_buster_keaton_gets_the_silent_comedies_too() {
    let mut taste = Taste::default();
    for id in SEEN {
        watched(&mut taste, id, 0.5);
    }
    watched(&mut taste, "general", 0.95);
    let found = picks(&taste);
    assert!(found.contains(&"goat".to_string()), "{found:?}");
    assert!(found.contains(&"ghost_train".to_string()), "{found:?}");
    // Nota proastă și lipsa notei tot nu trec.
    assert!(!found.contains(&"hercules".to_string()), "{found:?}");
    assert!(!found.contains(&"the_weight".to_string()), "{found:?}");
}
