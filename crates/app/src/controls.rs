//! Comutatoarele și butoanele radio din Setări și din configurarea de la prima
//! pornire. Aici e doar desenul; click-ul îl leagă fiecare ecran pe rândul lui.

use gpui::{Div, ParentElement, Styled, div, px, rgb};

use crate::theme::{ACCENT, TEXT};

/// Comutator pornit/oprit, 48×26, ca în design: coral când e pornit.
pub fn switch(on: bool) -> Div {
    let (track, knob_left) = match on {
        true => (ACCENT, 26.),
        false => (0x4A536B, 4.),
    };
    div()
        .relative()
        .flex_none()
        .w(px(48.))
        .h(px(26.))
        .rounded_full()
        .bg(rgb(track))
        .child(
            div()
                .absolute()
                .top(px(4.))
                .left(px(knob_left - 2.))
                .size(px(18.))
                .rounded_full()
                .bg(rgb(TEXT)),
        )
}

/// Cercul unui buton radio: inel coral cu punct în mijloc când e ales.
pub fn radio(on: bool) -> Div {
    let ring = match on {
        true => ACCENT,
        false => 0x384159,
    };
    let el = div()
        .flex_none()
        .size(px(20.))
        .rounded_full()
        .border_2()
        .border_color(rgb(ring))
        .flex()
        .items_center()
        .justify_center();
    match on {
        true => el.child(div().size(px(10.)).rounded_full().bg(rgb(ACCENT))),
        false => el,
    }
}

/// Cutia în care stă o secțiune de setări: fundal puțin mai deschis, colțuri rotunjite.
pub fn section_box() -> Div {
    div()
        .p(px(20.))
        .flex()
        .flex_col()
        .gap(px(14.))
        .rounded(px(12.))
        .bg(rgb(0x151B2B))
        .border_1()
        .border_color(rgb(0x2A3247))
}
