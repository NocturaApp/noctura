//! Cele două taburi ale browserului de add-on-uri: „Add-on-uri oficiale” și
//! „Add-on-uri comunitate”. Arată ca bara din Setări, ca să se vadă că sunt două
//! liste diferite, nu un filtru; în configurare stau primele pe pasul „Surse”.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div,
    px, rgb,
};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::settings_parts::LINE;
use crate::theme::{ACCENT, TEXT, TEXT_MUTED};

pub fn addon_tabs(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    let community = noctura.settings.browse.community;
    div()
        .flex()
        .gap(px(28.))
        .border_b_1()
        .border_color(rgb(LINE))
        .child(tab("Add-on-uri oficiale", false, !community, cx))
        .child(tab("Add-on-uri comunitate", true, community, cx))
}

fn tab(
    label: &'static str,
    community: bool,
    active: bool,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let pick =
        cx.listener(move |noctura, _: &ClickEvent, _, cx| noctura.browse_community(community, cx));
    let link = div()
        .id(("addon-tab", community as usize))
        .py(px(12.))
        .text_size(px(16.))
        .cursor_pointer()
        .on_press(pick)
        .child(tr(label));
    match active {
        // Linia coral stă peste linia gri a barei, ca la taburile din Setări.
        true => link
            .font_weight(FontWeight::BOLD)
            .border_b_3()
            .border_color(rgb(ACCENT))
            .mb(px(-1.)),
        false => link
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(TEXT_MUTED))
            .hover(|s| s.text_color(rgb(TEXT))),
    }
}
