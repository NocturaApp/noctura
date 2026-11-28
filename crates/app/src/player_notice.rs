//! Mesajul din mijlocul playerului când filmul n-a putut porni, de exemplu când
//! discul e plin. Fără el, playerul ar arăta doar imaginea titlului și ar părea că
//! se încarcă la nesfârșit. Stă sub comenzi, ca „Înapoi” să rămână la îndemână.

use gpui::{Div, FontWeight, ParentElement, Styled, div, px, rgba};

use crate::icon::icon;
use crate::lang::tr;
use crate::player::PlayerState;
use crate::theme::TEXT;

pub fn notice(state: &PlayerState) -> Div {
    let layer = div().absolute().size_full();
    let Some(text) = state.notice else {
        return layer;
    };
    let card = div()
        .max_w(px(520.))
        .flex()
        .items_center()
        .gap(px(14.))
        .px(px(24.))
        .py(px(18.))
        .rounded(px(12.))
        .bg(rgba(0x111626E6))
        .text_size(px(17.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(icon("info", 26., TEXT))
        .child(div().flex_1().child(tr(text)));
    layer.flex().items_center().justify_center().child(card)
}
