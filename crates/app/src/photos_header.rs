//! Capul albumului ales: numele mare și descrierea în stânga, iar în dreapta
//! cât din album s-a descărcat deja, ca să se vadă că pozele vin pe rând.

use gpui::{Div, FontWeight, ParentElement, Styled, div, px, relative, rgb, rgba};

use crate::lang::tr;
use crate::photos_data::Album;
use crate::theme::{ACCENT, TEXT_MUTED};

pub fn album_header(album: &Album) -> Div {
    let title = div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .text_size(px(48.))
                .line_height(px(48.))
                .font_weight(FontWeight::BOLD)
                .child(album.name),
        )
        .child(
            div()
                .text_size(px(15.))
                .text_color(rgb(TEXT_MUTED))
                .child(tr(album.note)),
        );

    div()
        .flex()
        .flex_wrap()
        .items_end()
        .gap(px(16.))
        .child(title)
        .child(progress(album))
}

/// Bara de descărcare a albumului, cu „128 din 340 gata” lângă ea.
fn progress(album: &Album) -> Div {
    let done = album.ready as f32 / album.total as f32;
    let bar = div()
        .w(px(180.))
        .h(px(4.))
        .rounded_full()
        .bg(rgba(0xFFFFFF26))
        .child(
            div()
                .w(relative(done))
                .h_full()
                .rounded_full()
                .bg(rgb(ACCENT)),
        );

    div()
        .ml_auto()
        .flex()
        .items_center()
        .gap(px(12.))
        .text_size(px(14.))
        .text_color(rgb(TEXT_MUTED))
        .child(bar)
        .child(
            tr("{} din {} gata")
                .replacen("{}", &album.ready.to_string(), 1)
                .replacen("{}", &album.total.to_string(), 1),
        )
}
