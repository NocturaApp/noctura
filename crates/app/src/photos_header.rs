//! Capul albumului ales: numele mare și, dedesubt, autorul, drepturile și data,
//! iar în dreapta câte poze mari din album sunt deja pe disc.

use gpui::{Div, FontWeight, ParentElement, Styled, div, px, relative, rgb, rgba};

use crate::lang::tr;
use crate::photo_full::{full_key, full_size};
use crate::photos_albums::Album;
use crate::photos_meta::AlbumMeta;
use crate::photos_words::album_note;
use crate::theme::{ACCENT, TEXT_MUTED};

pub fn album_header(album: &Album) -> Div {
    let mut title = div().flex().flex_col().gap(px(8.)).child(
        div()
            .text_size(px(48.))
            .line_height(px(48.))
            .font_weight(FontWeight::BOLD)
            .child(album.title.clone()),
    );
    let mut el = div().flex().flex_wrap().items_end().gap(px(16.));
    if let Some(meta) = &album.meta {
        title = title.child(
            div()
                .text_size(px(15.))
                .text_color(rgb(TEXT_MUTED))
                .child(album_note(meta)),
        );
        el = el.child(title).child(progress(&album.id, meta));
        return el;
    }
    el.child(title)
}

/// Bara cu „12 din 109 gata”: pozele mari descărcate, care se văd și fără internet.
fn progress(id: &str, meta: &AlbumMeta) -> Div {
    let total = meta.photos.len();
    let mut ready = 0;
    for photo in &meta.photos {
        if full_size(&full_key(id, &photo.name)).is_some() {
            ready += 1;
        }
    }
    let done = match total {
        0 => 0.,
        _ => ready as f32 / total as f32,
    };
    let fill = div()
        .w(relative(done))
        .h_full()
        .rounded_full()
        .bg(rgb(ACCENT));
    let bar = div()
        .w(px(180.))
        .h(px(4.))
        .rounded_full()
        .bg(rgba(0xFFFFFF26))
        .child(fill);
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
                .replacen("{}", &ready.to_string(), 1)
                .replacen("{}", &total.to_string(), 1),
        )
}
