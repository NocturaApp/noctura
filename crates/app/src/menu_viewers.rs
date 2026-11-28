//! Celelalte profiluri în meniul avatarului, câte un rând cu avatarul mic, și
//! rândul care duce la „Cine se uită?”. Din profilul „Copii” cu PIN, clicul
//! cere întâi PIN-ul (`noctura_viewers.rs`).

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, Stateful, Styled, div, px, rgb,
};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::viewer::Viewer;
use crate::who_avatar::avatar;

pub fn viewer_rows(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    let mut rows = div().flex().flex_col();
    for viewer in &noctura.viewers.all.list {
        if viewer.id != noctura.viewers.all.current {
            rows = rows.child(viewer_row(viewer, cx));
        }
    }
    rows
}

fn viewer_row(viewer: &Viewer, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let id = viewer.id;
    row(("menu-viewer", id as usize))
        .child(avatar(viewer, 24.))
        .child(viewer.name.clone())
        .on_press(cx.listener(move |noctura, _: &ClickEvent, window, cx| {
            noctura.close_menu(cx);
            noctura.pick_viewer(id, window, cx);
        }))
}

pub fn manage_row(cx: &mut Context<Noctura>) -> Stateful<Div> {
    row(("menu-viewers", 0usize))
        .child(tr("Gestionează profilurile"))
        .on_press(cx.listener(|noctura, _: &ClickEvent, window, cx| {
            noctura.close_menu(cx);
            noctura.show_viewers(true, window, cx);
        }))
}

fn row(id: (&'static str, usize)) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(12.))
        .py(px(8.))
        .flex()
        .items_center()
        .gap(px(10.))
        .rounded(px(8.))
        .text_size(px(14.))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x252D42)))
}
