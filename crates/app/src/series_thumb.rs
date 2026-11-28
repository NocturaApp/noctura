//! Imaginea mică a unui episod, 160×90, cu bara de progres jos. Vine de la
//! Cinemeta când o are; altfel e imaginea serialului, ca rândul să nu fie gol.

use gpui::{Div, ObjectFit, ParentElement, Styled, StyledImage, div, px, relative, rgb, rgba};

use crate::series_show::Show;
use crate::theme::ACCENT;
use crate::thumbs::{art_image, web_image};
use crate::title_meta::Episode;

pub fn thumbnail(show: &Show, episode: &Episode, progress: f32) -> Div {
    let picture = match episode.thumbnail.as_ref().and_then(|url| web_image(url)) {
        Some(picture) => Some(picture),
        None => art_image(&show.item.art),
    };
    let mut el = div()
        .relative()
        .flex_none()
        .w(px(160.))
        .h(px(90.))
        .rounded(px(6.))
        .overflow_hidden()
        .bg(rgb(0x1B2234));
    if let Some(picture) = picture {
        el = el.child(
            picture
                .absolute()
                .size_full()
                .rounded(px(6.))
                .object_fit(ObjectFit::Cover),
        );
    }
    // Fără progres, bara nu se vede deloc.
    if progress > 0. {
        let fill = div().h_full().w(relative(progress)).bg(rgb(ACCENT));
        el = el.child(
            div()
                .absolute()
                .bottom_0()
                .w_full()
                .h(px(4.))
                .rounded_b(px(6.))
                .bg(rgba(0xFFFFFF33))
                .child(fill.rounded_b(px(6.))),
        );
    }
    el
}
