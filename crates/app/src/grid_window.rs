//! Ce rânduri din grilă se desenează: doar cele din jurul ecranului. Cu sute de
//! filme, grila întreagă se așeza și se desena la fiecare cadru de derulare, chiar
//! dacă se vedeau doar câteva rânduri; de acolo venea sacadarea la scroll.
//!
//! Poziția grilei pe ecran o aflăm abia la desen, deci folosim poziția din cadrul
//! trecut, cu un ecran întreg de rezervă deasupra și dedesubt. Dacă grila a sărit
//! mai mult (de exemplu, bara de derulare trasă repede), cerem încă un cadru.

use std::cell::Cell;
use std::time::{Duration, Instant};

use gpui::{App, Bounds, Canvas, Pixels, Window, canvas};

use crate::layout;

/// Cât timp după apariție mai rulează animația de intrare a cardurilor.
const ANIMATED_FOR: Duration = Duration::from_millis(1500);

#[derive(Clone, Copy)]
struct Seen {
    key: usize,
    /// Marginea de sus a grilei, față de fereastră, în cadrul trecut.
    top: f32,
    born: Instant,
}

thread_local! {
    static SEEN: Cell<Option<Seen>> = const { Cell::new(None) };
}

/// Rândurile de desenat, de la `first` până înainte de `end`.
pub fn rows_to_draw(key: usize, rows: usize, row_height: f32) -> (usize, usize) {
    let top = match SEEN.get() {
        Some(seen) if seen.key == key => seen.top,
        // O grilă nouă: n-o știm încă, o socotim sus; cadrul următor o îndreaptă.
        _ => {
            SEEN.set(Some(Seen {
                key,
                top: 0.,
                born: Instant::now(),
            }));
            0.
        }
    };
    range(top, rows, row_height)
}

fn range(top: f32, rows: usize, row_height: f32) -> (usize, usize) {
    let screen = layout::height();
    let first = ((-top - screen) / row_height).floor().max(0.) as usize;
    let end = ((-top + 2. * screen) / row_height).ceil().max(0.) as usize;
    (first.min(rows), end.min(rows))
}

/// Animația de intrare doar la prima apariție a grilei, nu și pentru rândurile
/// care apar mai târziu la derulare: altfel ar clipi la fiecare întoarcere.
pub fn animating(key: usize) -> bool {
    match SEEN.get() {
        Some(seen) if seen.key == key => seen.born.elapsed() < ANIMATED_FOR,
        _ => true,
    }
}

/// O pânză invizibilă peste grilă care notează unde a ajuns grila pe ecran.
pub fn watcher(key: usize, drawn: (usize, usize), rows: usize, row_height: f32) -> Canvas<()> {
    let note = move |bounds: Bounds<Pixels>, window: &mut Window, _: &mut App| {
        let top = f32::from(bounds.origin.y);
        if let Some(mut seen) = SEEN.get() {
            if seen.key == key {
                seen.top = top;
                SEEN.set(Some(seen));
            }
        }
        if range(top, rows, row_height) != drawn {
            window.refresh();
        }
    };
    canvas(note, |_, _, _, _| {})
}
