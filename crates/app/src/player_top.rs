//! Bara de sus a playerului: săgeata „Înapoi” și semnul protecției (vezi
//! `player_shield.rs`). Un gradient întunecă partea de sus a filmului, ca ele să se
//! vadă pe orice imagine.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, StatefulInteractiveElement,
    Styled, Window, div, linear_color_stop, linear_gradient, px, rgba,
};

use crate::icon::icon;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::player_shield::{Shield, badge};
use crate::theme::TEXT;
use crate::tooltip::tip;
use crate::window_buttons::left_room;

pub fn top_bar(shield: Shield, window: &Window, cx: &mut Context<Noctura>) -> Div {
    // Ca în meniul de sus: loc pentru butoanele ferestrei de pe macOS.
    let left = left_room(window, 96., 32.);
    let shade = linear_gradient(
        180.,
        linear_color_stop(rgba(0x000000B3), 0.),
        linear_color_stop(rgba(0x00000000), 1.),
    );
    let back = div()
        .id("player-back")
        .occlude()
        .size(px(48.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .hover(|s| s.bg(rgba(0xFFFFFF1A)))
        .tooltip(tip(tr("Înapoi (Esc)").to_string()))
        .on_click(
            cx.listener(|noctura, _: &ClickEvent, window, cx| noctura.leave_player(window, cx)),
        )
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
                .child(badge(shield)),
        )
}
