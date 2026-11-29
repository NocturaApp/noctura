//! „Pentru că ai văzut X”: un rând cu titluri care seamănă cu X.

use crate::because::because_shelves;
use crate::taste::Taste;
use crate::taste_tests_util::{NOW, film, ids, pool_of, ready, watched};

#[test]
fn a_finished_film_gets_a_row_of_lookalikes() {
    let mut films = vec![ready(film("Seen", &["Drama"], &["Ana"]))];
    for index in 0..6 {
        films.push(ready(film(&format!("same{index}"), &["Drama"], &["Ana"])));
    }
    films.push(ready(film("genre-only", &["Drama"], &["Ion"])));
    let pool = pool_of(films);
    let mut taste = Taste::default();
    watched(&mut taste, "Seen", 0.95);
    let shelves = because_shelves(&pool, &taste, 1, NOW);
    assert_eq!(shelves.len(), 1);
    assert!(shelves[0].name.contains("Seen"));
    // Doar genul în comun nu ajunge.
    assert!(!ids(&shelves[0].cards).contains(&"genre-only".to_string()));
}
