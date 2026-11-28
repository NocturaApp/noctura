//! Nota IMDb ca etichetă: „IMDb” auriu într-un chenar subțire și nota albă,
//! îngroșată. Ca simplu text gri („IMDb 7.8”) se pierdea printre an și durată;
//! plin, în galbenul lor de pe site, sărea în ochi mai tare decât tot restul
//! aplicației, care e închisă la culoare și are un singur accent, portocaliul.
//! O folosesc cardurile, imaginea mare de pe Acasă și fereastra de detalii.

use gpui::{Div, FontWeight, ParentElement, Styled, div, px, rgb, rgba};

/// Galbenul IMDb, potolit, ca să stea lângă textul alb-gri.
const IMDB_GOLD: u32 = 0xE3BF55;
/// Același auriu, pe jumătate transparent, pentru chenar.
const IMDB_EDGE: u32 = 0xE3BF5573;
/// Un fundal negru transparent, ca eticheta să se citească și pe o poză deschisă.
const IMDB_BACK: u32 = 0x00000059;

/// Eticheta, urmată de restul liniei (anul, durata, genurile); `size` e mărimea
/// textului din linie.
pub fn rating_line(rating: Option<f32>, line: String, size: f32) -> Div {
    let mut row = div().flex().items_center().gap(px(size * 0.6));
    if let Some(rating) = rating {
        row = row.child(badge(rating, size));
    }
    if !line.is_empty() {
        row = row.child(div().text_size(px(size)).child(line));
    }
    row
}

fn badge(rating: f32, size: f32) -> Div {
    let label = div()
        .px(px(size * 0.35))
        .rounded(px(size * 0.25))
        .border_1()
        .border_color(rgba(IMDB_EDGE))
        .bg(rgba(IMDB_BACK))
        .text_color(rgb(IMDB_GOLD))
        .text_size(px(size * 0.75))
        .font_weight(FontWeight::BOLD)
        .child("IMDb");
    div()
        .flex()
        .items_center()
        .gap(px(size * 0.35))
        .child(label)
        .child(
            div()
                .text_size(px(size))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(0xFFFFFF))
                .child(format!("{rating:.1}")),
        )
}
