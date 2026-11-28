//! Bara de sus a playerului: săgeata „Înapoi” și semnul „Protejat” (conexiunea
//! trece prin VPN). Un gradient întunecă partea de sus a filmului, ca ele să se
//! vadă pe orice imagine.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, StatefulInteractiveElement,
    Styled, Window, div, linear_color_stop, linear_gradient, px, rgb, rgba,
};

use crate::icon::icon;
use crate::lang::tr;
use crate::swell::Swell;
use crate::theme::{SAFE, TEXT};

pub fn top_bar(window: &Window, cx: &mut Context<Swell>) -> Div {
    // Ca în meniul de sus: lăsăm loc pentru butoanele ferestrei de pe macOS, care
    // dispar în ecran complet.
    let left = match window.is_fullscreen() {
        true => 32.,
        false => 96.,
    };
    let shade = linear_gradient(
        180.,
        linear_color_stop(rgba(0x000000B3), 0.),
        linear_color_stop(rgba(0x00000000), 1.),
    );
    let back = div()
        .id("player-back")
        .size(px(48.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .hover(|s| s.bg(rgba(0xFFFFFF1A)))
        .on_click(cx.listener(|swell, _: &ClickEvent, window, cx| swell.leave_player(window, cx)))
        .child(icon("player-back", 30., TEXT));

    div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(160.))
        .bg(shade)
        .child(
            div()
                .absolute()
                .top(px(24.))
                .left(px(left))
                .right(px(32.))
                .flex()
                .items_center()
                .gap(px(16.))
                .child(back)
                .child(protected()),
        )
}

/// Punctul turcoaz și „Protejat”, lipite de marginea dreaptă.
fn protected() -> Div {
    div()
        .ml_auto()
        .flex()
        .items_center()
        .gap(px(8.))
        .text_size(px(13.))
        .text_color(rgb(0xC8F4EF))
        .child(div().size(px(8.)).rounded_full().bg(rgb(SAFE)))
        .child(tr("Protejat"))
}
