//! Un rând de pe Acasă: titlul și cardurile, derulabile pe orizontală.
//! Fiecare rând are un id propriu, ca GPUI să țină minte unde a rămas derularea.
//! Titlul și săgețile sunt în `row_arrows.rs`.

use gpui::{
    App, Context, InteractiveElement, IntoElement, ParentElement, ScrollWheelEvent,
    StatefulInteractiveElement, Styled, Window, div, px, wheel_gesture_is_vertical,
};

use crate::card::card;
use crate::catalog::Shelf;
use crate::focus_scroll::scroll_area;
use crate::home_window::{cards_to_draw, row_near, row_watcher, space_for};
use crate::layout;
use crate::noctura::Noctura;
use crate::row_arrows::{ROW_GROUP, row_title, with_arrows};

pub fn row(index: usize, shelf: &Shelf, cx: &mut Context<Noctura>) -> impl IntoElement {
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
    // Doar cardurile din jurul ecranului; restul e loc gol (`home_window.rs`).
    let count = shelf.cards.len();
    let (first, end) = cards_to_draw(index, count);
    if first > 0 {
        strip = strip.child(space_for(first));
    }
    for c in &shelf.cards[first..end] {
        strip = strip.child(card(c, cx));
    }
    if end < count {
        strip = strip.child(space_for(count - end));
    }

    div()
        .group(ROW_GROUP)
        .relative()
        .child(row_watcher(index, row_near(index)).absolute().size_full())
        .flex()
        .flex_col()
        .gap(px(4.))
        .on_scroll_wheel(keep_sideways_scroll_in_row)
        .child(div().flex().child(row_title(index, shelf.name.clone(), cx)))
        .child(with_arrows(index, strip, cx))
}

/// GPUI trimite fiecare gest de derulare și rândului, și paginii. Pe trackpad,
/// un gest spre lateral are mereu și puțină mișcare verticală, deci pagina se
/// mișca odată cu rândul. Cât timp gestul e lateral, nu-l mai dăm paginii; GPUI
/// ține minte direcția întregului gest (`wheel_gesture.rs` din patch).
fn keep_sideways_scroll_in_row(event: &ScrollWheelEvent, window: &mut Window, cx: &mut App) {
    let delta = event.delta.pixel_delta(window.line_height());
    if !wheel_gesture_is_vertical(delta) {
        cx.stop_propagation();
    }
}
