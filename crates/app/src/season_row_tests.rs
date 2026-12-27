//! Rândul de sărbători: apare doar cât ține sărbătoarea, fără filmele văzute.

use noctura_core::season::Season;

use crate::catalog::Shelf;
use crate::profile::{Profile, profile};
use crate::season_films::SeasonFilms;
use crate::season_row::{season_cards, without_shown};
use crate::taste::Taste;
use crate::taste_tests_util::{NOW, film, ids, pool_of, ready, watched};

const CHRISTMAS: Option<Season> = Some(Season::Christmas);

fn found() -> Option<SeasonFilms> {
    Some(SeasonFilms {
        season: Season::Christmas,
        films: vec![
            ready(film("elf", &["Comedy"], &[])),
            ready(film("krampus", &["Horror"], &[])),
        ],
    })
}

#[test]
fn a_new_profile_gets_christmas_films_at_christmas() {
    let cards = season_cards(
        &found(),
        CHRISTMAS,
        &Profile::default(),
        &Taste::default(),
        1,
    );
    assert_eq!(cards.len(), 2);
}

#[test]
fn the_row_leaves_when_the_season_ends() {
    let (profile, taste) = (Profile::default(), Taste::default());
    assert!(season_cards(&found(), None, &profile, &taste, 1).is_empty());
    let valentine = Some(Season::Valentine);
    assert!(season_cards(&found(), valentine, &profile, &taste, 1).is_empty());
    assert!(season_cards(&None, CHRISTMAS, &profile, &taste, 1).is_empty());
}

#[test]
fn taste_orders_the_row_and_watched_films_leave_it() {
    let mut taste = Taste::default();
    watched(&mut taste, "seen", 0.95);
    let pool = pool_of(vec![ready(film("seen", &["Horror"], &[]))]);
    let likes = profile(&taste, &pool, NOW);
    let cards = season_cards(&found(), CHRISTMAS, &likes, &taste, 1);
    assert_eq!(ids(&cards), ["krampus", "elf"]);
    watched(&mut taste, "krampus", 0.95);
    let cards = season_cards(&found(), CHRISTMAS, &likes, &taste, 1);
    assert_eq!(ids(&cards), ["elf"]);
}

#[test]
fn a_film_from_the_season_row_is_not_recommended_twice() {
    let (profile, taste) = (Profile::default(), Taste::default());
    let mut cards = season_cards(&found(), CHRISTMAS, &profile, &taste, 1);
    let first = Shelf::new("Crăciun", vec![cards[0].clone()]);
    without_shown(&mut cards, &[first]);
    assert_eq!(cards.len(), 1);
}
