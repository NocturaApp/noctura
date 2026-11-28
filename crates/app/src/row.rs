//! Un rând de pe Acasă: titlul și cardurile, derulabile pe orizontală.
//! Fiecare rând are un id propriu, ca GPUI să țină minte unde a rămas derularea.

use gpui::{
    App, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, ScrollWheelEvent,
    StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::card::card;
use crate::catalog::Shelf;
use crate::focus_scroll::scroll_area;
use crate::lang::tr;
use crate::layout;
use crate::swell::Swell;

pub fn row(index: usize, shelf: &Shelf, cx: &mut Context<Swell>) -> impl IntoElement {
    let mut strip = scroll_area(("row", index))
        .flex()
        .gap(px(10.))
        .overflow_x_scroll()
        .px(px(layout::side()))
        .pt(px(18.))
        .pb(px(30.));
    // Altfel GPUI transformă derularea verticală în orizontală când mouse-ul e
    // peste rând, iar pagina n-ar mai coborî lin.
    strip.style().restrict_scroll_to_axis = Some(true);
    for c in &shelf.cards {
        strip = strip.child(card(c, cx));
    }

    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .on_scroll_wheel(keep_sideways_scroll_in_row)
        .child(
            div()
                .px(px(layout::side()))
                .text_size(px(22.))
                .font_weight(FontWeight::BOLD)
                .child(tr(shelf.name)),
        )
        .child(strip)
}

/// GPUI trimite fiecare gest de derulare și rândului, și paginii. Pe trackpad,
/// un gest spre lateral are mereu și puțină mișcare verticală, deci pagina se
/// mișca odată cu rândul. Când gestul e mai mult lateral, nu-l mai dăm paginii.
fn keep_sideways_scroll_in_row(event: &ScrollWheelEvent, window: &mut Window, cx: &mut App) {
    let delta = event.delta.pixel_delta(window.line_height());
    if delta.x.abs() > delta.y.abs() {
        cx.stop_propagation();
    }
}
