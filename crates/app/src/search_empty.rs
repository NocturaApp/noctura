//! Mesajul pentru o căutare fără rezultate: ce s-a căutat și ce merge încercat.

use gpui::{Div, FontWeight, ParentElement, Styled, div, px, rgb};

use crate::icon::icon;
use crate::lang::tr;
use crate::theme::{SURFACE, TEXT_MUTED};

pub fn no_results(query: &str) -> Div {
    let title = tr("Niciun rezultat pentru „{}”").replace("{}", query);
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
                .child(tr(
                    "Încearcă alt titlu, un gen, ca Comedie sau Groază, ori un studio.",
                )),
        )
}
