//! „Recomandate pentru tine”: ce a văzut omul alege ce i se arată.

use crate::film::Film;
use crate::profile::profile;
use crate::recommend::recommended;
use crate::taste::Taste;
use crate::taste_tests_util::{NOW, film, ids, pool_of, watched};

/// Cu afiș și notă, ca să treacă de `recommend_rules.rs`: aici se testează scorul.
fn ready(mut film: Film) -> Film {
    film.poster = Some("poster.jpg".to_string());
    film.rating = Some(7.);
    film
}

fn pool() -> crate::film_pool::Pool {
    pool_of(vec![
        ready(film("comedy1", &["Comedy"], &[])),
        ready(film("horror1", &["Horror"], &[])),
        ready(film("both", &["Horror", "Thriller"], &[])),
        ready(film("seen", &["Horror", "Thriller"], &[])),
    ])
}

fn picks(taste: &Taste) -> Vec<String> {
    let pool = pool();
    let profile = profile(taste, &pool, NOW);
    ids(&recommended(&pool, &profile, taste, 1, NOW))
}

#[test]
fn nothing_seen_means_no_row() {
    assert!(picks(&Taste::default()).is_empty());
}

#[test]
fn a_finished_film_brings_its_genres_and_hides_itself() {
    let mut taste = Taste::default();
    watched(&mut taste, "seen", 0.95);
    // „both” are ambele genuri ale lui „seen”; comedia nu are niciunul.
    assert_eq!(picks(&taste), ["both", "horror1"]);
}

#[test]
fn a_film_left_after_minutes_counts_against_its_genre() {
    let mut taste = Taste::default();
    watched(&mut taste, "comedy1", 0.95);
    watched(&mut taste, "horror1", 0.02);
    let pool = pool();
    let profile = profile(&taste, &pool, NOW);
    assert!(profile.like("g:horror") < 0.);
    assert_eq!(picks(&taste), Vec::<String>::new());
}

#[test]
fn one_director_does_not_fill_the_row() {
    let mut films = vec![ready(film("seen", &["Drama"], &["Ana"]))];
    for index in 0..6 {
        films.push(ready(film(&format!("ana{index}"), &["Drama"], &["Ana"])));
    }
    films.push(ready(film("other", &["Drama"], &["Ion"])));
    let pool = pool_of(films);
    let mut taste = Taste::default();
    watched(&mut taste, "seen", 0.95);
    let profile = profile(&taste, &pool, NOW);
    let found = ids(&recommended(&pool, &profile, &taste, 1, NOW));
    let place = found.iter().position(|id| id == "other").unwrap();
    // Fără variație, „other” ar fi ultimul: are doar genul, nu și regizorul.
    assert!(place < 6, "{found:?}");
}
