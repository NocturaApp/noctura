//! O pastilă pe care se poate apăsa: filtre de gen, albume, sugestii de căutare.
//! Cea aleasă e albă pe fundal deschis; celelalte sunt doar conturate.

use gpui::{Div, InteractiveElement, ParentElement, Stateful, Styled, div, px, rgb};

use crate::theme::{BG, TEXT, TEXT_MUTED};

pub fn chip(
    id: impl Into<gpui::ElementId>,
    label: impl Into<gpui::SharedString>,
    active: bool,
) -> Stateful<Div> {
    let el = div()
        .id(id)
        .h(px(36.))
        .px(px(16.))
        .flex()
        .items_center()
        .rounded_full()
        .text_size(px(14.))
        .cursor_pointer()
        .child(label.into());
    match active {
        true => el.bg(rgb(TEXT)).text_color(rgb(BG)),
        false => el
            .border_1()
            .border_color(rgb(0x384159))
            .text_color(rgb(TEXT_MUTED))
            .hover(|s| s.bg(rgb(0x1F2638)).text_color(rgb(TEXT))),
    }
}
