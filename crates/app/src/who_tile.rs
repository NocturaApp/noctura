//! O dală de pe „Cine se uită?”: avatarul rotund, mare, și numele dedesubt. Un clic intră
//! în profil sau, când omul gestionează profilurile, deschide formularul lui.
//! Tot aici dala „Adaugă profil”.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, Stateful, Styled, div, px, rgb,
};

use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::theme::{ACCENT, TEXT_MUTED};
use crate::viewer::Viewer;
use crate::who_avatar::avatar;

const SIZE: f32 = 128.;

pub fn viewer_tile(viewer: &Viewer, managing: bool, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let id = viewer.id;
    let press = cx.listener(move |noctura, _: &ClickEvent, window, cx| match managing {
        true => noctura.open_viewer_form(Some(id), window, cx),
        false => noctura.pick_viewer(id, window, cx),
    });
    let mut under = div().flex().flex_col().items_center().gap(px(4.));
    under = under.child(div().text_size(px(17.)).child(viewer.name.clone()));
    if viewer.kids {
        under = under.child(note(tr("Copii")).text_color(rgb(ACCENT)));
    }
    if managing {
        under = under.child(note(tr("Schimbă")));
    }
    frame(("viewer", id as usize), avatar(viewer, SIZE))
        .child(under)
        .on_press(press)
}

pub fn add_tile(cx: &mut Context<Noctura>) -> Stateful<Div> {
    let press = cx.listener(|noctura, _: &ClickEvent, window, cx| {
        noctura.open_viewer_form(None, window, cx);
    });
    let plus = div()
        .size(px(SIZE))
        .rounded_full()
        .border_2()
        .border_color(rgb(0x384159))
        .flex()
        .items_center()
        .justify_center()
        .child(icon("plus", 44., TEXT_MUTED));
    frame(("viewer-add", 0usize), plus)
        .child(div().text_size(px(17.)).child(tr("Adaugă profil")))
        .on_press(press)
}

/// Rama comună: avatarul se luminează sub mouse, ca la orice buton.
fn frame(id: (&'static str, usize), picture: Div) -> Stateful<Div> {
    div()
        .id(id)
        .w(px(SIZE + 16.))
        .p(px(8.))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(12.))
        .rounded(px(12.))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x1A2133)))
        .child(picture)
}

fn note(text: &str) -> Div {
    div()
        .text_size(px(13.))
        .text_color(rgb(TEXT_MUTED))
        .child(text.to_string())
}
