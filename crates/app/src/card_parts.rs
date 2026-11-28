//! Piesele mici ale unui card: titlul cu linia de sub el, butoanele rotunde,
//! semnul „scos din cache” și bara de progres. Separate de `card.rs`, ca fiecare fișier să rămână scurt.

use gpui::{
    Div, FontWeight, InteractiveElement, ParentElement, Styled, div, px, relative, rgb, rgba,
};

use crate::card::RADIUS;
use crate::icon::icon;
use crate::theme::{ACCENT, BG, TEXT, TEXT_ON_ART};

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

/// Titlul jos pe card, cu anul și nota IMDb (sau cât a mai rămas) dedesubt.
/// Linia stă mereu la vedere, ca titlul să nu plutească deasupra unui loc gol.
pub fn title_and_info(name: String, info: String) -> Div {
    let mut text = div()
        .absolute()
        .left(px(14.))
        .right(px(14.))
        .bottom(px(14.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(
            div()
                .text_size(px(20.))
                .font_weight(FontWeight::BOLD)
                .line_height(relative(1.1))
                .child(name),
        );
    if !info.is_empty() {
        let line = div()
            .text_size(px(13.))
            .text_color(rgb(TEXT_ON_ART))
            .opacity(0.85);
        text = text.child(line.child(info));
    }
    text
}

/// Butoanele de la hover, în colțul de sus, ca să nu împingă titlul; `group` e
/// grupul cardului care le arată.
pub fn hover_buttons(group: &'static str, plus: bool) -> Div {
    let buttons = div()
        .absolute()
        .top(px(10.))
        .left(px(10.))
        .flex()
        .gap(px(8.))
        .opacity(0.)
        .group_hover(group, |s| s.opacity(1.))
        .child(circle_button("play", true));
    match plus {
        true => buttons.child(circle_button("plus", false)),
        false => buttons,
    }
}
