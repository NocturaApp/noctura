//! Trăsăturile unui film ca chei.

use crate::film_keys::{keys, words};
use crate::taste_tests_util::film;

#[test]
fn title_words_skip_numbers_and_small_words() {
    assert_eq!(words("The Lord of the Rings: Part 2"), ["lord", "rings"]);
    assert_eq!(words("Spider-Man 3"), ["spider", "man"]);
}

#[test]
fn keys_name_every_trait() {
    let mut film = film("Heat", &["Crime"], &["Michael Mann"]);
    film.year = Some(1995);
    film.cast = vec!["Al Pacino".to_string()];
    assert_eq!(
        keys(&film),
        [
            "g:crime",
            "c:al pacino",
            "d:michael mann",
            "y:1990",
            "w:heat"
        ]
    );
}
