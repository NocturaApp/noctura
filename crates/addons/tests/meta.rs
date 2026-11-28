//! Cataloagele și detaliile: câmpurile scrise în mai multe feluri se citesc la fel.

use noctura_addons::{parse_catalog, parse_meta};

#[test]
fn catalog_skips_broken_titles_and_reads_any_year() {
    let titles = parse_catalog(include_str!("fixtures/catalog.json")).unwrap();
    assert_eq!(titles.len(), 3);
    assert_eq!(titles[0].year(), Some(1922));
    // `releaseInfo` ca număr, nu ca text.
    assert_eq!(titles[1].year(), Some(1968));
    assert_eq!(titles[1].poster, None);
    assert_eq!(titles[2].year(), Some(2011));
}

#[test]
fn catalog_titles_have_genres_as_list_or_text() {
    let titles = parse_catalog(include_str!("fixtures/catalog.json")).unwrap();
    assert_eq!(titles[0].genre_list(), ["Fantasy", "Horror"]);
    assert_eq!(titles[1].genre_list(), ["Horror", "Thriller"]);
    assert!(titles[2].genre_list().is_empty());
}

#[test]
fn movie_details_have_cast_genres_and_runtime() {
    let meta = parse_meta(include_str!("fixtures/meta_movie.json")).unwrap();
    assert_eq!(meta.name, "Nosferatu");
    assert_eq!(meta.year(), Some(1922));
    assert_eq!(meta.minutes(), Some(94));
    assert_eq!(meta.genre_list(), ["Fantasy", "Horror"]);
    assert_eq!(meta.cast_list(), ["Max Schreck", "Alexander Granach"]);
    assert_eq!(meta.directors(), ["F.W. Murnau"]);
    assert!(meta.background.unwrap().contains("background"));
}

#[test]
fn series_details_list_the_episodes() {
    let meta = parse_meta(include_str!("fixtures/meta_series.json")).unwrap();
    assert_eq!(meta.genre_list(), ["Action", "Adventure", "Drama"]);
    assert_eq!(meta.videos.len(), 3);
    let second = &meta.videos[2];
    assert_eq!(second.label(), "The Kingsroad");
    assert_eq!(
        (second.season_no(), second.episode_no()),
        (Some(1), Some(2))
    );
    assert_eq!(meta.videos[1].label(), "Winter Is Coming");
    assert_eq!(meta.videos[1].id, "tt0944947:1:1");
}

#[test]
fn unknown_title_is_an_error() {
    assert!(parse_meta(r#"{"meta":null}"#).is_err());
    assert!(parse_meta("{}").is_err());
}
