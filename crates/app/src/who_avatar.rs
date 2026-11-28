//! Avatarul unui profil, rotund: desenul ales din `avatars.rs` sau, fără el, un
//! cerc în culoarea profilului cu prima literă a numelui. Același desen în bara
//! de sus, în meniul profilului, pe „Cine se uită?” și în formularul de profil.

use gpui::{Div, FontWeight, ObjectFit, ParentElement, Styled, StyledImage, div, img, px, rgb};

use crate::avatars::{avatar_asset, known};
use crate::theme::TEXT;
use crate::viewer::Viewer;
use crate::who_colors::avatar_color;

pub fn avatar(viewer: &Viewer, size: f32) -> Div {
    let circle = div()
        .flex_none()
        .size(px(size))
        .rounded_full()
        .overflow_hidden()
        .bg(rgb(avatar_color(viewer.color)));
    if known(&viewer.picture) {
        let picture = img(avatar_asset(&viewer.picture))
            .size_full()
            .rounded_full()
            .object_fit(ObjectFit::Cover);
        return circle.child(picture);
    }
    circle
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(size * 0.45))
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(TEXT))
        .child(viewer.initial())
}
