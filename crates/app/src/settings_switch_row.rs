//! Rândul cu comutator din Setări: titlu, explicație și comutatorul din dreapta.
//! Separat de `settings_parts.rs`, pentru că doar el ascultă click-uri și schimbă
//! o preferință.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div,
    px, rgb,
};

use crate::controls::{section_box, switch};
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::theme::TEXT_MUTED;

/// O setare pornit/oprit cu titlu și explicație. Tot rândul se poate apăsa,
/// nu doar comutatorul, ca să nu trebuiască țintit butonul mic.
pub fn switch_row(
    id: &'static str,
    title: &'static str,
    about: &'static str,
    on: bool,
    flip: fn(&mut Noctura, &mut Context<Noctura>),
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let click = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
        flip(noctura, cx);
        cx.notify();
    });
    let text = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::BOLD)
                .child(tr(title)),
        )
        .child(
            div()
                .text_size(px(14.))
                .text_color(rgb(TEXT_MUTED))
                .child(tr(about)),
        );
    section_box()
        .id(id)
        .flex_row()
        .items_center()
        .gap(px(16.))
        .cursor_pointer()
        .on_press(click)
        .child(text)
        .child(switch(on))
}
