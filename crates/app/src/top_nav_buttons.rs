//! Cum arată butoanele din dreapta meniului de sus: cercul de 44 px, bulina cu
//! numărul descărcărilor, punctul protecției și avatarul profilului. Separat de
//! `top_nav_actions.rs`, care le leagă de meniurile lor.

use gpui::{Div, FontWeight, InteractiveElement, ParentElement, Styled, div, px, rgb};

use crate::icon::icon;
use crate::player_shield::Shield;
use crate::theme::{ACCENT, BG, SAFE, TEXT, WARN};

/// Buton rotund de 44 px, destul de mare ca să fie ușor de nimerit.
pub fn round_button(name: &str) -> Div {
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

pub fn count_badge(count: usize) -> Div {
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

/// Turcoaz doar când VPN-ul sau proxy-ul chiar merg acum; altfel galben.
pub fn shield_dot(now: Shield) -> Div {
    let color = match now {
        Shield::Protected => SAFE,
        _ => WARN,
    };
    div()
        .absolute()
        .top(px(9.))
        .right(px(9.))
        .size(px(9.))
        .rounded_full()
        .bg(rgb(color))
        .border_2()
        .border_color(rgb(BG))
}

pub fn profile() -> Div {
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
        .relative()
        .h(px(44.))
        .flex()
        .items_center()
        .gap(px(6.))
        .pl(px(6.))
        .cursor_pointer()
        .child(avatar)
        .child(icon("chevron-down", 14., TEXT))
}
