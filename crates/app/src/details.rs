//! Fereastra de detalii a unui titlu, deschisă peste Acasă la click pe un card
//! sau pe „Mai multe”. Se închide cu X, cu Escape sau la click în afara ei.

use gpui::{
    Context, Deferred, FocusHandle, InteractiveElement, KeyDownEvent, MouseButton, MouseDownEvent,
    ParentElement, StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::catalog::Details;
use crate::demo_details;
use crate::details_body::body;
use crate::details_header::header;
use crate::home::Home;
use crate::overlay::{backdrop, window_layer};
use crate::theme::SURFACE;

/// Titlul deschis și butoanele apăsate în fereastră.
pub struct DetailsState {
    pub details: Details,
    pub in_list: bool,
    pub keep: bool,
    pub versions_open: bool,
    /// A câta sursă din listă se redă; 0 e cea aleasă automat.
    pub picked: usize,
}

impl DetailsState {
    pub fn new(name: &'static str) -> Self {
        DetailsState {
            details: demo_details::details(name),
            in_list: false,
            keep: false,
            versions_open: false,
            picked: 0,
        }
    }
}

pub fn details_layer(
    state: &DetailsState,
    focus: &FocusHandle,
    window: &Window,
    cx: &mut Context<Home>,
) -> Deferred {
    let close = cx.listener(|home, _: &MouseDownEvent, _, cx| home.close_details(cx));
    let escape = cx.listener(|home, event: &KeyDownEvent, _, cx| {
        if event.keystroke.key == "escape" {
            home.close_details(cx);
        }
    });

    // `block_mouse_except_scroll`: click-urile pe fereastră nu ajung la fundal
    // (care ar închide-o), dar rotița derulează în continuare lista.
    let dialog = div()
        .w(px(940.))
        .flex_none()
        .rounded(px(12.))
        .overflow_hidden()
        .bg(rgb(SURFACE))
        .shadow_2xl()
        .block_mouse_except_scroll()
        .child(header(state, cx))
        .child(body(state, cx));

    let scroll = div()
        .id("details-scroll")
        .track_focus(focus)
        .on_key_down(escape)
        .size_full()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .items_center()
        .py(px(48.))
        .child(dialog);

    window_layer(
        3,
        backdrop(window, 0x070A12E6)
            .on_mouse_down(MouseButton::Left, close)
            .child(scroll),
    )
}
