//! Piesele mici ale unui card: butoanele rotunde, semnul „scos din cache” și
//! bara de progres. Separate de `card.rs`, ca fiecare fișier să rămână scurt.

use gpui::{Div, ParentElement, Styled, div, px, relative, rgb, rgba};

use crate::card::RADIUS;
use crate::icon::icon;
use crate::theme::{ACCENT, BG, TEXT};

pub fn circle_button(name: &str, filled: bool) -> Div {
    let el = div()
        .size(px(28.))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center();
    match filled {
        true => el.bg(rgb(TEXT)).child(icon(name, 14., BG)),
        false => el
            .border_2()
            .border_color(rgba(0xFFFFFFB3))
            .child(icon(name, 14., TEXT)),
    }
}

/// Fișierul a fost scos din cache; la Play se descarcă din nou.
pub fn out_of_cache_badge() -> Div {
    div()
        .absolute()
        .top(px(10.))
        .right(px(10.))
        .size(px(28.))
        .rounded_full()
        .bg(rgba(0x000000A6))
        .flex()
        .items_center()
        .justify_center()
        .child(icon("download", 14., TEXT))
}

pub fn progress_bar(progress: f32) -> Div {
    div()
        .absolute()
        .bottom_0()
        .w_full()
        .h(px(4.))
        .rounded_b(px(RADIUS))
        .bg(rgba(0xFFFFFF33))
        .child(
            div()
                .h_full()
                .w(relative(progress))
                .rounded_bl(px(RADIUS))
                .bg(rgb(ACCENT)),
        )
}
