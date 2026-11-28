//! Treapta de calitate din „Detalii stream”: un film tăiat pentru ecran lat
//! trebuie să rămână „1080p”, nu „804p”.

use crate::player_stats_values::standard_lines;

#[test]
fn wide_films_keep_their_step() {
    assert_eq!(standard_lines(1920, 804), 1080);
    assert_eq!(standard_lines(1920, 1080), 1080);
    assert_eq!(standard_lines(3840, 1600), 2160);
    assert_eq!(standard_lines(1280, 536), 720);
}

#[test]
fn small_films_keep_their_height() {
    assert_eq!(standard_lines(640, 480), 480);
}
