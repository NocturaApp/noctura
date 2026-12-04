//! Teste pentru treptele de calitate și alegerea „Automată” (`quality.rs`).

use noctura_torrent::GB;

use crate::goal::Goal;
use crate::quality::{auto_quality, step};

#[test]
fn steps() {
    assert_eq!(step(Some(2160)), 2160);
    assert_eq!(step(Some(1080)), 1080);
    assert_eq!(step(Some(576)), 480);
    assert_eq!(step(None), 0);
}

/// 4K doar pe un ecran 4K și cu loc pe disc; puțin loc coboară la 720p.
#[test]
fn automatic() {
    assert_eq!(auto_quality(2880, Some(100 * GB), Goal::Streaming), 2160);
    assert_eq!(auto_quality(2880, Some(10 * GB), Goal::Streaming), 1080);
    assert_eq!(auto_quality(1664, Some(100 * GB), Goal::Streaming), 1080);
    assert_eq!(auto_quality(1664, Some(5 * GB), Goal::Streaming), 720);
}

#[test]
fn best_picture_takes_4k_on_a_retina_screen() {
    assert_eq!(auto_quality(1664, Some(100 * GB), Goal::Picture), 2160);
    assert_eq!(auto_quality(1664, Some(10 * GB), Goal::Picture), 1080);
    assert_eq!(auto_quality(1080, Some(100 * GB), Goal::Picture), 1080);
}
