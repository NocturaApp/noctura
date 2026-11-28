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
/// GPUI micșorează imaginile fără mipmap-uri, deci o imagine mult mai mare decât
/// locul ei iese zimțată (pe Windows, la 100%, coroana devenea un inel subțire).
/// De aceea sunt două: 56 px pentru logo-ul mic, 160 px pentru cel mare, fiecare
/// de cel mult două ori mai mare decât pe ecran, și pe ecranele Retina.
pub fn app_icon(size: f32) -> Img {
    let file = match size <= 32. {
        true => "brand/noctura-small.png",
        false => "brand/noctura.png",
    };
    img(file).size(px(size)).flex_none()
}
