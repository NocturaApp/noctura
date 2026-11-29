//! Studiourile: ce citim de la TMDB, pe care le alegem, cum ajung filmele lor în
//! recomandări și în rândul „De la X”, și că fără TMDB nu se schimbă nimic.

use std::collections::HashMap;

use crate::favorite_studios::favorite_studios;
use crate::film::Film;
use crate::film_pool::film_pool;
use crate::movies_list::MoviesState;
use crate::noctura_studios::learn_studios;
use crate::profile::{Profile, profile};
use crate::recommend::recommended;
use crate::recommend_profile_tests::{SEEN, films};
use crate::recommend_rules_tests::movie;
use crate::studio_films::film_of;
use crate::studio_rows::studio_shelves;
use crate::taste::Taste;
use crate::taste_tests_util::{NOW, ids, pool_of, watched};
use crate::tmdb_company::ids_in;
use crate::tmdb_studios::{Studio, studios_in};

const MARVEL: &str = "Marvel Studios";

fn studio(id: u64, name: &str) -> Studio {
    Studio {
        id,
        name: name.to_string(),
    }
}

fn marvel(id: &str, year: u32, rating: f32) -> Film {
    Film {
        studios: vec![MARVEL.to_string()],
        ..movie(id, year, &["Action", "Sci-Fi"], Some(rating))
    }
}

fn known() -> HashMap<String, Studio> {
    let mut known = HashMap::new();
    known.insert("marvel studios".to_string(), studio(420, MARVEL));
    known.insert("pixar".to_string(), studio(3, "Pixar"));
    known
}

#[test]
fn tmdb_answers_are_read_and_nonsense_is_empty() {
    let details = r#"{"title":"Avengers","production_companies":[
        {"id":420,"name":"Marvel Studios","logo_path":"/x.png"}]}"#;
    assert_eq!(studios_in(details), [studio(420, MARVEL)]);
    let page = r#"{"page":1,"results":[{"id":299534,"title":"Endgame"},{"id":24428}]}"#;
    assert_eq!(ids_in(page), [299534, 24428]);
    assert!(studios_in("<html>").is_empty());
    assert!(ids_in("").is_empty());
}

#[test]
fn the_two_most_liked_known_studios_are_asked() {
    let mut profile = Profile::default();
    let likes = [
        ("p:pixar", 4.),
        ("p:marvel studios", 6.),
        ("p:a24", 9.),
        ("p:mic", 1.),
    ];
    for (key, like) in likes {
        profile.likes.insert(key.to_string(), like);
    }
    // A24 nu are id știut, „mic” e sub limită.
    assert_eq!(
        favorite_studios(&profile, &known()),
        [studio(420, MARVEL), studio(3, "Pixar")]
    );
    assert!(favorite_studios(&profile, &HashMap::new()).is_empty());
}

#[test]
fn a_cinemeta_meta_becomes_a_film_of_the_studio() {
    let meta = serde_json::from_str(
        r#"{"id":"tt4154796","type":"movie","name":"Avengers: Endgame",
        "releaseInfo":"2019","poster":"p.jpg","genres":["Action"],
        "cast":["Robert Downey Jr.","Chris Evans"],"director":["Anthony Russo"],
        "imdbRating":"8.4"}"#,
    )
    .unwrap();
    let film = film_of("tt4154796", &meta, MARVEL);
    assert_eq!(film.title, "Avengers: Endgame");
    assert_eq!((film.year, film.rating), (Some(2019), Some(8.4)));
    assert_eq!(film.cast[0], "Robert Downey Jr.");
    assert_eq!(film.studios, [MARVEL]);
}

#[test]
fn studio_films_join_the_pool_and_fill_what_is_known() {
    let mut movies = MoviesState::default();
    movies
        .actor_films
        .push(movie("endgame", 2019, &["Action"], None));
    movies.studio_films.push(marvel("endgame", 2019, 8.4));
    let pool = film_pool(&movies);
    assert_eq!(pool.films.len(), 1);
    assert_eq!(pool.get("endgame").unwrap().studios, [MARVEL]);
}

#[test]
fn without_an_answer_from_tmdb_nothing_changes() {
    let mut taste = Taste::default();
    taste.learn(movie("hulk", 2008, &["Action"], Some(6.6)));
    taste.learn(movie("ironman", 2008, &["Action"], Some(7.9)));
    let mut known = HashMap::new();
    let found = vec![
        ("hulk".to_string(), None),
        ("ironman".to_string(), Some(vec![studio(420, MARVEL)])),
        ("nu_e_atins".to_string(), Some(vec![studio(3, "Pixar")])),
    ];
    learn_studios(&mut taste.facts, &mut known, found);
    assert!(taste.facts["hulk"].studios.is_empty());
    assert_eq!(taste.facts["ironman"].studios, [MARVEL]);
    assert_eq!(known.len(), 1);
    // Studiourile rămân și când detaliile filmului vin din nou (`note_meta`).
    taste.learn(movie("ironman", 2008, &["Action"], Some(7.9)));
    assert_eq!(taste.facts["ironman"].studios, [MARVEL]);
}

#[test]
fn a_marvel_fan_gets_the_films_and_a_row_from_the_studio() {
    let mut taste = Taste::default();
    for id in SEEN.iter().chain(&["ironman", "ragnarok"]) {
        watched(&mut taste, id, 0.95);
    }
    taste.learn(marvel("ironman", 2008, 7.9));
    taste.learn(marvel("ragnarok", 2017, 7.9));
    let mut pool = pool_of(films());
    let liked = profile(&taste, &pool, NOW);
    assert_eq!(favorite_studios(&liked, &known()), [studio(420, MARVEL)]);
    assert!(studio_shelves(&pool, &liked, &taste, 1).is_empty());
    // Ce aduce TMDB pentru Marvel Studios, prin Cinemeta.
    let found = [
        ("endgame", 2019, 8.4),
        ("guardians", 2014, 8.0),
        ("winter_soldier", 2014, 7.7),
        ("black_panther", 2018, 7.3),
        ("doctor_strange", 2016, 7.5),
    ];
    for (id, year, rating) in found {
        pool.add(marvel(id, year, rating));
    }
    pool.add(marvel("ironman", 2008, 7.9));
    let shelves = studio_shelves(&pool, &liked, &taste, 1);
    assert_eq!(shelves[0].name.as_ref(), "De la Marvel Studios");
    let row = ids(&shelves[0].cards);
    assert!(!row.contains(&"ironman".to_string()), "{row:?}");
    let picked = ids(&recommended(&pool, &liked, &taste, 1, NOW));
    assert!(picked.contains(&"endgame".to_string()), "{picked:?}");
}
