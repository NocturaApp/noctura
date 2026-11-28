//! Pastila „Versiune nouă · 0.2.0” din meniul de sus, cât timp pe GitHub e o
//! versiune mai nouă decât aceasta (`noctura_update.rs`). Click deschide pagina
//! release-ului în browser, de unde omul ia pachetul pentru sistemul lui.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div,
    px, rgb,
};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::theme::ACCENT;
use crate::update_check::RELEASES;

pub fn update_pill(version: &str, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let open = cx.listener(|_, _: &ClickEvent, _, cx| cx.open_url(RELEASES));
    div()
        .id("new-version")
        .h(px(32.))
        .px(px(14.))
        .flex()
        .items_center()
        .rounded_full()
        .border_1()
        .border_color(rgb(ACCENT))
        .text_color(rgb(ACCENT))
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .child(format!("{} · {version}", tr("Versiune nouă")))
        .on_press(open)
}
