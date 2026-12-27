//! Când începe și când se termină fiecare sărbătoare, și listele ei de filme.

use std::collections::HashSet;

use crate::season::{Season, season_on};

#[test]
fn christmas_lasts_from_december_to_epiphany() {
    assert_eq!(season_on(11, 30), None);
    assert_eq!(season_on(12, 1), Some(Season::Christmas));
    assert_eq!(season_on(12, 27), Some(Season::Christmas));
    assert_eq!(season_on(1, 6), Some(Season::Christmas));
    assert_eq!(season_on(1, 7), None);
}

#[test]
fn the_other_seasons_end_on_their_day() {
    assert_eq!(season_on(10, 14), None);
    assert_eq!(season_on(10, 31), Some(Season::Halloween));
    assert_eq!(season_on(11, 1), None);
    assert_eq!(season_on(2, 14), Some(Season::Valentine));
    assert_eq!(season_on(2, 15), None);
}

#[test]
fn an_ordinary_day_has_no_season() {
    assert_eq!(season_on(7, 12), None);
}

#[test]
fn every_list_fills_a_row_without_repeats() {
    for season in [Season::Christmas, Season::Halloween, Season::Valentine] {
        let films = season.films();
        let unique: HashSet<_> = films.iter().collect();
        assert_eq!(unique.len(), films.len());
        assert!(films.len() >= crate::rows::ROW_MOST);
        assert!(films.iter().all(|id| id.starts_with("tt")));
    }
}
