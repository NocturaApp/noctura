//! Procentul de pornire: crește cu torrentul, apoi cu mpv, și nu ajunge la 100
//! înainte de primul cadru.

use crate::player_percent::start_percent;

#[test]
fn torrent_fills_the_first_part() {
    assert_eq!(start_percent(0., false, 0.), 0.);
    assert_eq!(start_percent(0.5, false, 0.), 45.);
    assert_eq!(start_percent(1., false, 0.), 90.);
}

#[test]
fn mpv_fills_the_rest_but_never_100() {
    assert_eq!(start_percent(1., true, 0.), 90.);
    assert_eq!(start_percent(0.3, true, 100.), 99.);
    assert_eq!(start_percent(2., false, 500.), 90.);
}
