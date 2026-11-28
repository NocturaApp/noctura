//! Butoanele configurării: cel coral duce mai departe, cel gri se întoarce.
//! Aceeași formă pentru toate, ca „Începe”, „Continuă” și „Înapoi” să se potrivească.

use gpui::{Div, FontWeight, InteractiveElement, ParentElement, Styled, div, px, rgb, rgba};

use crate::lang::tr;
use crate::theme::{ACCENT, TEXT};

pub fn primary_button(label: &'static str) -> Div {
    button(label)
        .bg(rgb(ACCENT))
        .text_color(rgb(TEXT))
        .hover(|s| s.bg(rgb(0xFF8F73)))
}

pub fn ghost_button(label: &'static str) -> Div {
    button(label)
        .bg(rgba(0x5E678266))
        .hover(|s| s.bg(rgba(0x5E678299)))
}

/// Eticheta vine în română și se traduce aici, unde se desenează.
fn button(label: &'static str) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .h(px(52.))
        .px(px(28.))
        .rounded(px(8.))
        .text_size(px(17.))
        .font_weight(FontWeight::BOLD)
        .cursor_pointer()
        .child(tr(label))
}
