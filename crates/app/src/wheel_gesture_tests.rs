//! Un gest de derulare rămâne în direcția în care a pornit (`wheel_gesture.rs`
//! din patch-ul GPUI). Pe Windows prin Moonlight, bucățile lui laterale vin ca
//! evenimente separate și mișcau rândurile de filme în timp ce pagina cobora.

use std::thread::sleep;
use std::time::Duration;

use gpui::{point, px, wheel_gesture_is_vertical};

#[test]
fn a_vertical_gesture_ignores_its_sideways_pieces() {
    // O pauză, ca testul să pornească un gest nou.
    sleep(Duration::from_millis(300));
    assert!(wheel_gesture_is_vertical(point(px(0.), px(-40.))));
    assert!(wheel_gesture_is_vertical(point(px(-12.), px(0.))));
    assert!(wheel_gesture_is_vertical(point(px(0.), px(-30.))));
}

#[test]
fn after_a_pause_a_sideways_gesture_moves_the_row() {
    sleep(Duration::from_millis(300));
    assert!(!wheel_gesture_is_vertical(point(px(-25.), px(2.))));
    assert!(!wheel_gesture_is_vertical(point(px(0.), px(-3.))));
}
