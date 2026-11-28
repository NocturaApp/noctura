//! Titlul fiecărui pas din configurare: „PASUL 2 DIN 5”, titlul mare și o frază
//! care spune de ce contează pasul. Separat de `setup_parts.rs`, unde stau cardurile.

use gpui::{Div, FontWeight, ParentElement, Styled, div, px, relative, rgb};

use crate::lang::tr;
use crate::setup::STEPS;
use crate::theme::{ACCENT, TEXT_MUTED};

/// „PASUL 2 DIN 5”, titlul mare și o frază care spune de ce contează pasul.
pub fn step_heading(step: usize, title: &'static str, about: &'static str) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .mb(px(8.))
        .child(
            div()
                .text_size(px(13.))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(ACCENT))
                .child(
                    tr("PASUL {pas} DIN {total}")
                        .replace("{pas}", &(step + 1).to_string())
                        .replace("{total}", &STEPS.to_string()),
                ),
        )
        .child(
            div()
                .text_size(px(crate::layout::pick(44., 30.)))
                .line_height(relative(1.05))
                .font_weight(FontWeight::BOLD)
                .child(tr(title)),
        )
        .child(
            div()
                .text_size(px(17.))
                .line_height(relative(1.5))
                .text_color(rgb(TEXT_MUTED))
                .child(tr(about)),
        )
}
