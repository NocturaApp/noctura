//! Fereastra unui serial, deschisă peste ecranul Seriale la click pe un card.
//! Se închide cu X, cu Escape sau la click în afara ei, ca fereastra unui film.

use gpui::{
    Context, Deferred, InteractiveElement, KeyDownEvent, MouseButton, MouseDownEvent,
    ParentElement, StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::anim::{fade, fade_up};
use crate::focus_scroll::scroll_area;
use crate::layout;
use crate::noctura::Noctura;
use crate::overlay::{backdrop, window_layer};
use crate::series_body::body;
use crate::series_header::header;
use crate::theme::SURFACE;

pub fn series_layer(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Deferred {
    let close = cx.listener(|noctura, _: &MouseDownEvent, _, cx| noctura.close_series(cx));
    let escape = cx.listener(|noctura, event: &KeyDownEvent, _, cx| {
        if event.keystroke.key == "escape" {
            noctura.close_series(cx);
        }
    });

    // `block_mouse_except_scroll`: click-urile pe fereastră nu ajung la fundal
    // (care ar închide-o), dar rotița derulează în continuare lista de capitole.
    let dialog = div()
        // Pe ferestre mici fereastra ia toată lățimea, cu o margine mică.
        .w_full()
        .max_w(px(940.))
        .flex_none()
        .rounded(px(12.))
        .overflow_hidden()
        .bg(rgb(SURFACE))
        .shadow_2xl()
        .block_mouse_except_scroll()
        .child(header(noctura, cx))
        .child(body(&noctura.series, cx));

    let scroll = scroll_area("series-scroll")
        .track_focus(&noctura.series.focus)
        .on_key_down(escape)
        .size_full()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .items_center()
        .px(px(layout::pick(48., 16.)))
        .pt(px(layout::pick(48., 16.)))
        .child(fade_up("series-dialog", 36., dialog))
        // GPUI nu ține cont de marginea de jos a unei zone care se derulează.
        .child(div().flex_none().h(px(layout::pick(48., 16.))));

    // Fundalul se întunecă treptat, iar fereastra urcă în locul ei peste el.
    let layer = backdrop(window, 0x070A12E6)
        .on_mouse_down(MouseButton::Left, close)
        .child(scroll);
    window_layer(3, div().child(fade("series-backdrop", 220, layer)))
}
