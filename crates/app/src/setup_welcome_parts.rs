//! Bucățile primului pas din configurare: logo-ul mare și cele trei promisiuni,
//! fiecare apărând puțin după cea de dinainte. Separat de `setup_welcome.rs`, ca
//! pasul să se citească de sus în jos.

use gpui::{
    AnimationElement, Div, FontWeight, ParentElement, SharedString, Styled, div, px, relative, rgb,
    rgba,
};

use crate::anim::fade_up_after;
use crate::icon::{app_icon, icon};
use crate::lang::tr;
use crate::theme::{ACCENT, SAFE, TEXT_ON_ART};

/// Cele trei promisiuni ale aplicației, una sub alta.
pub fn promises(turn: usize) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(promise(
            turn,
            0,
            "setup-film",
            ACCENT,
            "Merge cu add-on-urile Stremio și cu Internet Archive.",
        ))
        .child(promise(
            turn,
            1,
            "play",
            ACCENT,
            "Pornesc imediat, cât timp se descarcă.",
        ))
        .child(promise(
            turn,
            2,
            "shield",
            SAFE,
            "Adresa ta IP rămâne ascunsă, prin VPN-ul sau proxy-ul tău.",
        ))
}

pub fn logo() -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(18.))
        .child(app_icon(72.))
        .child(
            div()
                .text_size(px(crate::layout::pick(88., 48.)))
                .line_height(relative(1.))
                .font_weight(FontWeight::BOLD)
                .child("Noctura"),
        )
}

/// Un rând al promisiunii; fiecare apare cu 120 ms după cel de dinainte.
fn promise(
    turn: usize,
    index: usize,
    icon_name: &str,
    color: u32,
    text: &'static str,
) -> AnimationElement<Div> {
    let badge = div()
        .size(px(36.))
        .flex_none()
        .rounded_full()
        .bg(rgba(0xFFFFFF14))
        .flex()
        .items_center()
        .justify_center()
        .child(icon(icon_name, 18., color));
    let row = div()
        .flex()
        .items_center()
        .gap(px(14.))
        .text_size(px(17.))
        .text_color(rgb(TEXT_ON_ART))
        .child(badge)
        .child(div().flex_1().min_w(px(0.)).child(tr(text)));
    let id = format!("setup-hi-promise-{index}-{turn}");
    fade_up_after(SharedString::from(id), 300 + 120 * index as u64, row)
}
