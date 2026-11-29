//! Cardurile goale ale grilei. Rândurile departe de ecran nu se construiesc
//! (`grid_window.rs`); la o derulare repede, cu bara trasă jos, ele se văd un
//! cadru-două până le construiește grila, iar înainte acolo era o pagină goală.
//! Acum în locul lor se desenează dreptunghiuri rotunjite, cât cardurile, direct
//! cu `paint_quad`: sute de rânduri ca elemente ar costa cât grila întreagă.
//! Tot aici e rândul care pulsează la capăt cât vine pagina următoare.

use gpui::{
    App, Bounds, Canvas, Div, ParentElement, Pixels, Styled, Window, canvas, div, fill, point, px,
    rgb, size,
};

use crate::card::RADIUS;
use crate::grid::{GAP, ROW_GAP, columns_and_width};
use crate::skeleton::empty_card;
use crate::theme::SURFACE;

/// Locul a `rows` rânduri nedesenate, cu `cards` carduri cu totul (ultimul rând
/// poate fi pe jumătate). Se pictează doar rândurile care cad pe ecran.
pub fn skeleton_rows(rows: usize, cards: usize, height: f32) -> Canvas<()> {
    let (columns, width) = columns_and_width();
    let paint = move |bounds: Bounds<Pixels>, _: (), window: &mut Window, _: &mut App| {
        let top = f32::from(bounds.origin.y);
        let left = f32::from(bounds.origin.x);
        let screen = f32::from(window.viewport_size().height);
        let step = height + ROW_GAP;
        let first = (-top / step).floor().max(0.) as usize;
        let end = (((screen - top) / step).ceil().max(0.) as usize).min(rows);
        for row in first..end {
            let y = top + row as f32 * step;
            for column in 0..columns {
                if row * columns + column >= cards {
                    break;
                }
                let x = left + column as f32 * (width + GAP);
                let card = Bounds::new(point(px(x), px(y)), size(px(width), px(height)));
                window.paint_quad(fill(card, rgb(SURFACE)).corner_radii(px(RADIUS)));
            }
        }
    };
    let count = rows as f32;
    canvas(|_, _, _| {}, paint)
        .w_full()
        .h(px(count * height + (count - 1.) * ROW_GAP))
}

/// Un rând întreg de carduri care pulsează, sub grilă, cât e pe drum pagina următoare.
pub fn loading_row() -> Div {
    let (columns, width) = columns_and_width();
    let height = (width * 9. / 16.).floor();
    let mut row = div().flex().gap_x(px(GAP));
    for index in 0..columns {
        row = row.child(empty_card(("grid-loading", index), width, height));
    }
    row
}
