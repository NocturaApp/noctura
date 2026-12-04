//! Noctura: un gest de derulare merge într-o singură direcție, cea în care a
//! pornit, până când omul se oprește puțin.
//!
//! De ce: pe Windows, mai ales printr-un desktop la distanță (Moonlight), un
//! gest pe trackpad ajunge ca evenimente separate, unele doar pe verticală și
//! altele doar pe orizontală. Privit eveniment cu eveniment, cele orizontale
//! par gesturi laterale curate și mișcau rândurile de filme în timp ce pagina
//! cobora. Ținând minte direcția întregului gest, le putem ignora.

use std::cell::Cell;
use std::time::{Duration, Instant};

use crate::{Pixels, Point};

/// După o pauză atât de lungă, următorul eveniment pornește un gest nou.
const GESTURE_PAUSE: Duration = Duration::from_millis(250);

thread_local! {
    /// Ultimul eveniment văzut și dacă gestul lui e vertical.
    static GESTURE: Cell<Option<(Instant, bool)>> = const { Cell::new(None) };
}

/// `true` dacă gestul din care face parte `delta` e vertical. Se poate chema de
/// mai multe ori pentru același eveniment (rândul, pagina, aplicația): toți
/// primesc același răspuns, pentru că primul apel a stabilit direcția.
pub fn wheel_gesture_is_vertical(delta: Point<Pixels>) -> bool {
    let now = Instant::now();
    let vertical = match GESTURE.get() {
        Some((last, vertical)) if now.duration_since(last) < GESTURE_PAUSE => vertical,
        _ => delta.y.abs() >= delta.x.abs(),
    };
    GESTURE.set(Some((now, vertical)));
    vertical
}
