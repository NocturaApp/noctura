//! Piesele comune ale pașilor din configurare: titlul pasului, cardul unei
//! opțiuni, rândul cu comutator și eticheta unui câmp. Stau aici ca
//! toți pașii să arate la fel. Textele primite sunt în română și se traduc aici,
//! unde se desenează, ca pașii să nu se ocupe de limbă.

use gpui::{
    Div, FontWeight, InteractiveElement, ParentElement, Styled, div, px, relative, rgb, rgba,
};

use crate::controls::{radio, switch};
use crate::lang::tr;
use crate::setup::STEPS;
use crate::theme::{ACCENT, SURFACE, TEXT_MUTED};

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

/// Cardul unei opțiuni dintr-o listă cu un singur răspuns. `tag` poate fi gol.
pub fn option_card(on: bool, label: &'static str, tag: &'static str, about: &'static str) -> Div {
    // Sub mouse marginea se luminează puțin; cea aleasă rămâne coral.
    let (border, hovered) = match on {
        true => (ACCENT, ACCENT),
        false => (0x2A3247, 0x4A536B),
    };
    let mut title = div().flex().items_center().gap(px(10.)).child(
        div()
            .text_size(px(16.))
            .font_weight(FontWeight::BOLD)
            .child(tr(label)),
    );
    if !tag.is_empty() {
        title = title.child(
            div()
                .px(px(8.))
                .py(px(2.))
                .rounded(px(4.))
                .bg(rgba(0xFF7A5926))
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(ACCENT))
                .child(tr(tag)),
        );
    }
    card(border)
        .cursor_pointer()
        .hover(move |s| s.border_color(rgb(hovered)))
        .child(radio(on))
        .child(texts(title, about))
}

/// Un rând cu titlu, explicație și comutator în dreapta.
pub fn switch_row(on: bool, label: &'static str, about: &'static str) -> Div {
    let title = div()
        .text_size(px(16.))
        .font_weight(FontWeight::BOLD)
        .child(tr(label));
    card(0x2A3247)
        .cursor_pointer()
        .child(texts(title, about))
        .child(switch(on))
}

/// Eticheta de deasupra unui câmp de text.
pub fn field_label(text: &'static str) -> Div {
    div()
        .text_size(px(14.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(TEXT_MUTED))
        .child(tr(text))
}

fn card(border: u32) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(16.))
        .px(px(20.))
        .py(px(16.))
        .rounded(px(12.))
        .bg(rgb(SURFACE))
        .border_1()
        .border_color(rgb(border))
}

/// Titlul și explicația; `flex_1` le lasă să treacă pe rândul următor.
fn texts(title: Div, about: &'static str) -> Div {
    div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(title)
        .child(
            div()
                .text_size(px(14.))
                .line_height(relative(1.45))
                .text_color(rgb(TEXT_MUTED))
                .child(tr(about)),
        )
}
