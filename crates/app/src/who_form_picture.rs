//! Alegerea avatarului în formularul de profil: avatarele aplicației pe un rând,
//! plus primul cerc, cu inițiala, pentru „fără desen”. Cel ales are un inel.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, Stateful, Styled, div, px, rgb,
};

use crate::avatars::AVATARS;
use crate::focus_press::OnPress;
use crate::noctura::Noctura;
use crate::theme::TEXT;
use crate::viewer::Viewer;
use crate::who_avatar::avatar;

const SIZE: f32 = 48.;

pub fn picture_row(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    let form = &noctura.viewers.form;
    let old = form.editing.and_then(|id| noctura.viewers.all.get(id));
    let plain = Viewer {
        name: form.name.text.clone(),
        color: old.map(|viewer| viewer.color).unwrap_or(0),
        ..Viewer::default()
    };
    let mut row = div().flex().flex_wrap().gap(px(10.));
    row = row.child(choice(0, &plain, &form.picture, cx));
    for (index, name) in AVATARS.iter().enumerate() {
        let drawn = Viewer {
            picture: name.to_string(),
            ..plain.clone()
        };
        row = row.child(choice(index + 1, &drawn, &form.picture, cx));
    }
    row
}

/// Un cerc de ales; `index` îl deosebește pentru GPUI.
fn choice(index: usize, viewer: &Viewer, chosen: &str, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let picture = viewer.picture.clone();
    let ring = match picture == chosen {
        true => rgb(TEXT),
        false => rgb(0x00000000),
    };
    div()
        .id(("viewer-avatar", index))
        .p(px(3.))
        .rounded_full()
        .border_2()
        .border_color(ring)
        .cursor_pointer()
        .hover(|s| s.opacity(0.8))
        .child(avatar(viewer, SIZE))
        .on_press(cx.listener(move |noctura, _: &ClickEvent, _, cx| {
            noctura.viewers.form.picture = picture.clone();
            cx.notify();
        }))
}
