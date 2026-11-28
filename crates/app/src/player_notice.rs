//! Mesajul din mijlocul playerului când filmul n-a putut porni, de exemplu când
//! discul e plin. Fără el, playerul ar arăta doar imaginea titlului și ar părea că
//! se încarcă la nesfârșit. Stă sub comenzi, ca „Înapoi” să rămână la îndemână.

use gpui::{Div, FontWeight, ParentElement, Styled, div, px, rgba};

use crate::icon::icon;
use crate::lang::tr;
use crate::layout;
use crate::player::PlayerState;
use crate::theme::TEXT;

const PAD: f32 = 24.;
const ICON: f32 = 26.;
const GAP: f32 = 14.;

pub fn notice(state: &PlayerState) -> Div {
    let layer = div().absolute().size_full();
    let Some(text) = state.notice else {
        return layer;
    };
    // Lățimi date de mână: cu `flex_1` GPUI măsura textul greșit și rândul ieșea
    // din cartonaș, pe lângă marginea ferestrei.
    let width = (layout::width() - 48.).min(520.);
    let text_width = width - 2. * PAD - ICON - GAP;
    let card = div()
        .w(px(width))
        .flex()
        .items_center()
        .gap(px(GAP))
        .px(px(PAD))
        .py(px(18.))
        .rounded(px(12.))
        .bg(rgba(0x111626E6))
        .text_size(px(17.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(icon("info", ICON, TEXT))
        .child(div().w(px(text_width)).flex_none().child(tr(text)));
    layer.flex().items_center().justify_center().child(card)
}
