//! Avatarul unui profil: un pătrat în culoarea lui, cu prima literă a numelui.
//! Același desen în bara de sus, în meniul profilului și pe „Cine se uită?”.

use gpui::{Div, FontWeight, ParentElement, Styled, div, px, rgb};

use crate::theme::TEXT;
use crate::viewer::Viewer;
use crate::who_colors::avatar_color;

pub fn avatar(viewer: &Viewer, size: f32) -> Div {
    div()
        .flex_none()
        .size(px(size))
        .rounded(px(size / 5.))
        .bg(rgb(avatar_color(viewer.color)))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(size * 0.45))
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(TEXT))
        .child(viewer.initial())
}
