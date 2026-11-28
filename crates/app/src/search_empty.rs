//! Mesajele mari ale căutării: niciun rezultat pentru textul scris sau nicio
//! sursă care să fi răspuns. Amândouă spun ce merge încercat mai departe.

use gpui::{Div, FontWeight, ParentElement, Styled, div, px, rgb};

use crate::icon::icon;
use crate::lang::tr;
use crate::theme::{SURFACE, TEXT_MUTED};

pub fn no_results(query: &str) -> Div {
    let title = tr("Niciun rezultat pentru „{}”").replace("{}", query);
    message(
        title,
        tr("Încearcă alt titlu sau un nume. Sursele au mai ales titluri în engleză."),
    )
}

pub fn search_failed() -> Div {
    message(
        tr("Căutarea n-a mers").to_string(),
        tr("Nicio sursă n-a răspuns. Verifică legătura la internet și încearcă din nou."),
    )
}

fn message(title: String, advice: &'static str) -> Div {
    div()
        .py(px(48.))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(14.))
        .child(
            div()
                .size(px(64.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(rgb(SURFACE))
                .child(icon("search", 28., TEXT_MUTED)),
        )
        .child(
            div()
                .text_size(px(22.))
                .font_weight(FontWeight::BOLD)
                .child(title),
        )
        .child(
            div()
                .text_size(px(15.))
                .text_color(rgb(TEXT_MUTED))
                .child(advice),
        )
}
