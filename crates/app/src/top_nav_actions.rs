//! Butoanele din dreapta meniului de sus: căutare, descărcări active, starea
//! protecției IP (punctul turcoaz) și profilul. Separate, ca meniul să rămână scurt.

use gpui::{Div, FontWeight, InteractiveElement, ParentElement, Styled, div, px, rgb};

use crate::icon::icon;
use crate::theme::{ACCENT, BG, SAFE, TEXT};

pub fn actions() -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(round_button("search"))
        .child(round_button("download").child(count_badge(2)))
        .child(round_button("shield").child(safe_dot()))
        .child(profile())
}

/// Buton rotund de 44 px, destul de mare ca să fie ușor de nimerit.
fn round_button(name: &str) -> Div {
    div()
        .relative()
        .size(px(44.))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x252D42)))
        .child(icon(name, 22., TEXT))
}

fn count_badge(count: u32) -> Div {
    div()
        .absolute()
        .top(px(6.))
        .right(px(6.))
        .min_w(px(16.))
        .h(px(16.))
        .rounded_full()
        .bg(rgb(ACCENT))
        .text_color(rgb(0x1A0D08))
        .text_size(px(11.))
        .font_weight(FontWeight::BOLD)
        .flex()
        .items_center()
        .justify_center()
        .child(count.to_string())
}

/// Punctul turcoaz: IP-ul e protejat (VPN sau proxy activ).
fn safe_dot() -> Div {
    div()
        .absolute()
        .top(px(9.))
        .right(px(9.))
        .size(px(9.))
        .rounded_full()
        .bg(rgb(SAFE))
        .border_2()
        .border_color(rgb(BG))
}

fn profile() -> Div {
    let avatar = div()
        .size(px(34.))
        .rounded(px(8.))
        .bg(rgb(0x3B5BA9))
        .flex()
        .items_center()
        .justify_center()
        .font_weight(FontWeight::BOLD)
        .child("S");
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .pl(px(6.))
        .cursor_pointer()
        .child(avatar)
        .child(icon("chevron-down", 14., TEXT))
}
