//! Ecranul „Cine se uită?”: apare la pornire când sunt cel puțin două profiluri
//! și din meniul avatarului. Arată dalele profilurilor sau, pe rând, formularul
//! unui profil (`who_form.rs`) și cererea de PIN (`who_pin.rs`).

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Styled, Window, div,
    px, rgb,
};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::setup_buttons::{ghost_button, primary_button};
use crate::theme::BG;
use crate::who_form::viewer_form;
use crate::who_pin::pin_prompt;
use crate::who_tile::{add_tile, viewer_tile};

pub fn who_screen(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let state = &noctura.viewers;
    let body = match (state.leaving.is_some(), state.form.open) {
        (true, _) => pin_prompt(noctura, window, cx),
        (false, true) => viewer_form(noctura, window, cx),
        (false, false) => picker(noctura, cx),
    };
    div()
        .size_full()
        .bg(rgb(BG))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .p(px(40.))
        .child(body)
}

fn picker(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    let managing = noctura.viewers.managing;
    let title = match managing {
        true => tr("Gestionează profilurile"),
        false => tr("Cine se uită?"),
    };
    let mut tiles = div().flex().flex_wrap().justify_center().gap(px(24.));
    for viewer in &noctura.viewers.all.list {
        tiles = tiles.child(viewer_tile(viewer, managing, cx));
    }
    let el = div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(40.))
        .child(
            div()
                .text_size(px(44.))
                .font_weight(FontWeight::BOLD)
                .child(title),
        );
    // Din profilul „Copii” nu se fac și nu se schimbă profiluri.
    if noctura.kids() {
        return el.child(tiles);
    }
    let button = match managing {
        true => primary_button("Gata"),
        false => ghost_button("Gestionează profilurile"),
    };
    let button = button.id("viewers-manage").on_press(
        cx.listener(|noctura, _: &ClickEvent, window, cx| noctura.manage_viewers(window, cx)),
    );
    el.child(tiles.child(add_tile(cx))).child(button)
}
