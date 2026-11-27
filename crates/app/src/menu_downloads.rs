//! Meniul descărcărilor: fiecare descărcare activă, cu imagine, progres și viteză.

use gpui::{
    Context, Div, FontWeight, ObjectFit, ParentElement, Styled, StyledImage, div, img, px,
    relative, rgb, rgba,
};

use crate::catalog::{Download, art_path};
use crate::demo;
use crate::nav_menu::{divider, menu_item, panel};
use crate::theme::{ACCENT, TEXT_MUTED};
use crate::top_nav::TopNav;

pub fn downloads_panel(cx: &mut Context<TopNav>) -> Div {
    let downloads = demo::downloads();
    let mut el = panel(360.).child(
        div()
            .px(px(12.))
            .py(px(8.))
            .font_weight(FontWeight::BOLD)
            .child(format!("Descărcări active · {}", downloads.len())),
    );
    for d in &downloads {
        el = el.child(download_row(d));
    }
    el.child(divider())
        .child(menu_item("Vezi toate descărcările", cx))
}

fn download_row(d: &Download) -> Div {
    let thumb = img(art_path(d.art))
        .w(px(80.))
        .h(px(45.))
        .flex_none()
        .rounded(px(6.))
        .object_fit(ObjectFit::Cover);
    let bar = div().h(px(4.)).rounded_full().bg(rgba(0xFFFFFF26)).child(
        div()
            .h_full()
            .w(relative(d.progress))
            .rounded_full()
            .bg(rgb(ACCENT)),
    );
    let text = div()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .text_size(px(14.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(d.name),
        )
        .child(bar)
        .child(
            div()
                .text_size(px(12.))
                .text_color(rgb(TEXT_MUTED))
                .child(d.detail),
        );
    div()
        .px(px(12.))
        .py(px(8.))
        .flex()
        .items_center()
        .gap(px(12.))
        .child(thumb)
        .child(text)
}
