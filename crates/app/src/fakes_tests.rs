//! Teste pentru filmele false: durata prea scurtă și torentele știute ca false.

use noctura_addons::Play;

use crate::fakes::without_fakes;
use crate::noctura_fake_watch::too_short;
use crate::versions::Version;

fn torrent(hash: &str) -> Version {
    Version {
        addon: "A".to_string(),
        label: "1080p".to_string(),
        play: Play::Torrent {
            magnet: format!("magnet:?xt=urn:btih:{hash}"),
            file_idx: None,
            filename: None,
        },
    }
}

#[test]
fn half_an_hour_is_not_a_whole_film() {
    // Falsul „Jumanji” avea 34 de minute.
    assert!(too_short(2054., 110));
    assert!(!too_short(6500., 110));
    // O variantă tăiată rămâne un film, iar la scurtmetraje nu ne băgăm.
    assert!(!too_short(80. * 60., 110));
    assert!(!too_short(5. * 60., 15));
}

#[test]
fn a_known_fake_is_not_offered_again() {
    let bad = "1db83cfd21ec1503be6cc897283afdcdad3c4724";
    let good = "0000000000000000000000000000000000000001";
    let left = without_fakes(&[torrent(bad), torrent(good)], &[bad.to_string()]);
    assert_eq!(left.len(), 1);
    assert!(left[0].play == torrent(good).play);
}
