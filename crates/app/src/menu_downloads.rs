//! Meniul descărcărilor: fiecare descărcare activă, cu imagine, progres și viteză.

use gpui::{
    Context, Div, FontWeight, ObjectFit, ParentElement, Styled, StyledImage, div, img, px,
    relative, rgb, rgba,
};

use crate::catalog::{Download, art_path};
use crate::demo;
use crate::lang::tr;
use crate::nav_menu::{divider, menu_item, panel};
use crate::settings::SettingsTab;
use crate::swell::Swell;
use crate::theme::{ACCENT, TEXT_MUTED};

pub fn downloads_panel(cx: &mut Context<Swell>) -> Div {
    let downloads = demo::downloads();
    let mut el = panel(360.).child(
        div()
            .px(px(12.))
            .py(px(8.))
            .font_weight(FontWeight::BOLD)
            .child(tr("Descărcări active · {}").replace("{}", &downloads.len().to_string())),
    );
    for d in &downloads {
        el = el.child(download_row(d));
    }
    el.child(divider()).child(menu_item(
        "Stocare și descărcări",
        |s, w, cx| s.open_settings(SettingsTab::Storage, w, cx),
        cx,
    ))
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
        .min_w(px(0.))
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
                .child(tr(d.detail)),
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
