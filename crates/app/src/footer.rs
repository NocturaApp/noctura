//! Subsolul ecranelor: numele și versiunea aplicației, discret, la capătul
//! derulării. Versiunea vine din `Cargo.toml` la compilare, deci fiecare lansare
//! o schimbă singură, fără să ținem minte s-o scriem și aici.

use gpui::{Div, ParentElement, Styled, div, px, rgb};

use crate::settings_parts::NOTE;

/// „Noctura” e un nume, nu se traduce; de aceea textul nu trece prin `tr()`.
const VERSION: &str = concat!("Noctura ", env!("CARGO_PKG_VERSION"));

pub fn app_footer() -> Div {
    div()
        .pt(px(48.))
        .flex()
        .justify_center()
        .text_size(px(13.))
        .text_color(rgb(NOTE))
        .child(VERSION)
}
