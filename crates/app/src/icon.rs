//! Iconițele din `assets/icons`. GPUI le desenează ca mască, în culoarea dată,
//! deci același fișier SVG merge în orice culoare. Iconița aplicației e altfel:
//! eclipsa are mai multe culori, deci vine ca imagine (`assets/brand`), aceeași
//! ca în Dock, făcută din `scripts/icon/noctura.svg`. E tăiată la marginile
//! desenului (fără golul din jur pe care îl cere Dock-ul), ca să stea aliniată cu textul.

use gpui::{Img, Styled, Svg, img, px, rgb, svg};

pub fn icon(name: &str, size: f32, color: u32) -> Svg {
    svg()
        .path(format!("icons/{name}.svg"))
        .size(px(size))
        .flex_none()
        .text_color(rgb(color))
}

/// Iconița Noctura în culorile ei, pentru bara de sus și ecranul de bun venit.
pub fn app_icon(size: f32) -> Img {
    img("brand/noctura.png").size(px(size)).flex_none()
}
