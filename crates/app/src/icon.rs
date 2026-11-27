//! Iconițele din `assets/icons`. GPUI le desenează ca mască, în culoarea dată,
//! deci același fișier SVG merge în orice culoare.

use gpui::{Styled, Svg, px, rgb, svg};

pub fn icon(name: &str, size: f32, color: u32) -> Svg {
    svg()
        .path(format!("icons/{name}.svg"))
        .size(px(size))
        .flex_none()
        .text_color(rgb(color))
}
