//! Piesele panourilor din dreapta playerului (sunet, subtitrări, alte surse):
//! titlul unei coloane, o notă măruntă, coloana cu derulare și rândul pe care
//! se dă click. Aceleași peste tot, ca panourile să arate la fel.

use gpui::{
    Div, FontWeight, InteractiveElement, ParentElement, Stateful, StatefulInteractiveElement,
    Styled, div, px, rgb, rgba,
};

use crate::theme::{TEXT, TEXT_MUTED};

/// Lățimea unei coloane; panoul cu sunet și subtitrări are două.
pub const COLUMN: f32 = 280.;

/// „Sunet”, „Subtitrări”: mari și albe, ca să se vadă dintr-o privire unde
/// începe fiecare listă; notele de sub ele sunt mărunte și gri.
pub fn title(text: &str) -> Div {
    div()
        .px(px(12.))
        .pt(px(6.))
        .pb(px(8.))
        .text_size(px(19.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(TEXT))
        .child(text.to_string())
}

pub fn heading(text: &str) -> Div {
    div()
        .px(px(12.))
        .pt(px(10.))
        .pb(px(6.))
        .text_size(px(14.))
        .text_color(rgb(TEXT_MUTED))
        .child(text.to_string())
}

/// Limbile pot fi zeci, deci fiecare coloană are o înălțime maximă și se derulează singură.
pub fn column(id: &'static str, height: f32) -> Stateful<Div> {
    div()
        .id(id)
        .w(px(COLUMN))
        .max_h(px(height))
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap(px(2.))
}

/// Un rând pe care se dă click: o limbă, o pistă audio. Cel ales e coral.
pub fn line(id: (&'static str, usize), label: String, color: u32) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(12.))
        .py(px(10.))
        .rounded(px(8.))
        .text_size(px(15.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(color))
        .cursor_pointer()
        .hover(|s| s.bg(rgba(0xFFFFFF14)))
        .child(label)
}
