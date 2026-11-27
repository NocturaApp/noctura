//! Meniul profilului: setări, surse, creditele imaginilor și ieșirea din aplicație.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px, rgb,
};

use crate::nav_menu::{divider, menu_item, panel};
use crate::theme::TEXT_MUTED;
use crate::top_nav::TopNav;

pub fn profile_panel(cx: &mut Context<TopNav>) -> Div {
    let quit = div()
        .id("quit")
        .px(px(12.))
        .py(px(10.))
        .rounded(px(8.))
        .text_size(px(14.))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x252D42)))
        .on_click(cx.listener(|_, _: &ClickEvent, _, cx| cx.quit()))
        .child("Ieși din Swell");

    panel(240.)
        .child(header())
        .child(divider())
        .child(menu_item("Setări", cx))
        .child(menu_item("Surse și add-on-uri", cx))
        .child(menu_item("Credite imagini", cx))
        .child(divider())
        .child(quit)
}

fn header() -> Div {
    div()
        .px(px(12.))
        .py(px(8.))
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(div().font_weight(FontWeight::BOLD).child("Profilul tău"))
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(TEXT_MUTED))
                .child("Biblioteca de pe acest Mac"),
        )
}
