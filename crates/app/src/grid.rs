//! Cardurile așezate pe mai multe rânduri, cât încap în lățimea ferestrei.
//! Apar unul după altul, de la stânga la dreapta, la intrarea pe ecran. Se
//! desenează doar rândurile din jurul ecranului (`grid_window.rs`); celelalte
//! sunt un spațiu gol de aceeași înălțime, ca bara de derulare să rămână la fel.
//! Paginile construiesc și ele doar cardurile acelor rânduri (`cards_in_view`):
//! cu sute de filme, construirea tuturor cardurilor la fiecare cadru costa singură
//! peste 10 ms, deci derularea sacada chiar dacă se desenau doar câteva.

use std::ops::Range;

use gpui::{AnyElement, Div, IntoElement, ParentElement, Stateful, Styled, div, px};

use crate::anim::fade_up_after;
use crate::grid_window::{animating, rows_to_draw, watcher};
use crate::layout;

/// Lățimea cea mai mică a unui card și spațiile dintre carduri.
const MIN_CARD: f32 = 300.;
const GAP: f32 = 16.;
const ROW_GAP: f32 = 28.;

/// Care dintre cele `count` carduri ale grilei `key` trebuie construite acum.
pub fn cards_in_view(key: usize, count: usize) -> Range<usize> {
    let (columns, width) = columns_and_width();
    let height = (width * 9. / 16.).floor();
    let (first, end) = rows_to_draw(key, count.div_ceil(columns), height + ROW_GAP);
    (first * columns).min(count)..(end * columns).min(count)
}

/// `key` deosebește grilele între ele (și între vizite), ca animația să pornească din nou.
/// `cards` sunt doar cele din `cards_in_view(key, count)`, din `count` cu totul.
pub fn grid(key: usize, count: usize, cards: Vec<Stateful<Div>>) -> Div {
    let (columns, width) = columns_and_width();
    let height = (width * 9. / 16.).floor();
    let rows = count.div_ceil(columns);
    let (first, end) = rows_to_draw(key, rows, height + ROW_GAP);
    let animate = animating(key);
    let mut el = div().relative().flex().flex_col().gap_y(px(ROW_GAP)).child(
        watcher(key, (first, end), rows, height + ROW_GAP)
            .absolute()
            .size_full(),
    );
    if first > 0 {
        el = el.child(spacer(first, height));
    }
    let mut left = cards.into_iter().enumerate();
    for _ in first..end {
        let mut row = div().flex().gap_x(px(GAP));
        for (index, card) in left.by_ref().take(columns) {
            let card = card.w(px(width)).h(px(height));
            row = row.child(place(key, first * columns + index, card, animate));
        }
        el = el.child(row);
    }
    if end < rows {
        el = el.child(spacer(rows - end, height));
    }
    el
}

/// Întârzierea crește puțin cu fiecare card, dar nu peste o jumătate de secundă.
fn place(key: usize, index: usize, card: Stateful<Div>, animate: bool) -> AnyElement {
    if !animate {
        return div().child(card).into_any_element();
    }
    let delay = (index as u64 * 35).min(500);
    fade_up_after(("grid-card", key * 1000 + index), delay, div().child(card)).into_any_element()
}

/// Locul a `count` rânduri care nu se văd, cu spațiile dintre ele.
fn spacer(count: usize, height: f32) -> Div {
    let count = count as f32;
    div().h(px(count * height + (count - 1.) * ROW_GAP))
}

/// Cu carduri fixe de 300 px rămânea un gol în dreapta rândului. Încap atâtea
/// coloane câte permite fereastra, iar cardurile se lățesc ca să umple tot rândul.
fn columns_and_width() -> (usize, f32) {
    let room = layout::width() - 2. * layout::side();
    let columns = ((room + GAP) / (MIN_CARD + GAP)).floor().max(1.);
    // Rotunjit în jos, ca o fracțiune de pixel să nu mute ultimul card pe rândul următor.
    let width = ((room - GAP * (columns - 1.)) / columns).floor();
    (columns as usize, width)
}
