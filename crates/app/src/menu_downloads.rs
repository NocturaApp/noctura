//! Meniul descărcărilor: torentele pornite de la deschiderea aplicației, din motor,
//! cu imaginea titlului, progresul și ce face fiecare acum (`downloads_words.rs`).
//! Un seed se poate opri de aici; un film din player îl eliberează playerul. Dedesubt,
//! cât ocupă cache-ul. Fără motor sau fără torente, meniul spune doar asta.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ObjectFit, ParentElement, Styled,
    StyledImage, div, px, relative, rgb, rgba,
};
use swell_torrent::{Doing, Download};

use crate::downloads_words::{active_count, detail};
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::menu_downloads_cache::cache_line;
use crate::nav_menu::{divider, menu_item, panel};
use crate::settings::SettingsTab;
use crate::swell::Swell;
use crate::theme::{ACCENT, TEXT_MUTED};
use crate::thumbs::art_image;

pub fn downloads_panel(swell: &Swell, cx: &mut Context<Swell>) -> Div {
    let downloads = swell.downloads();
    let title = tr("Descărcări active · {}").replace("{}", &active_count(&downloads).to_string());
    let mut el = panel(360.).child(
        div()
            .px(px(12.))
            .py(px(8.))
            .font_weight(FontWeight::BOLD)
            .child(title),
    );
    if downloads.is_empty() {
        el = el.child(note(tr("Nicio descărcare de când ai deschis Swell.")));
    }
    for (index, download) in downloads.iter().enumerate() {
        el = el.child(download_row(index, download, swell, cx));
    }
    if let Some(line) = cache_line(swell) {
        el = el.child(divider()).child(note(line));
    }
    el.child(divider()).child(menu_item(
        "Stocare și descărcări",
        |s, w, cx| s.open_settings(SettingsTab::Storage, w, cx),
        cx,
    ))
}

fn note(text: impl Into<gpui::SharedString>) -> Div {
    div()
        .px(px(12.))
        .py(px(8.))
        .text_size(px(13.))
        .text_color(rgb(TEXT_MUTED))
        .child(text.into())
}

fn download_row(index: usize, d: &Download, swell: &Swell, cx: &mut Context<Swell>) -> Div {
    let item = swell.title_of_torrent(&d.info_hash);
    let name = match item {
        Some(item) => item.name.to_string(),
        None => d.name.clone(),
    };
    // Fără titlu știut (sau cât poza se descarcă) rămâne un dreptunghi gol.
    let mut thumb = div()
        .w(px(80.))
        .h(px(45.))
        .flex_none()
        .rounded(px(6.))
        .overflow_hidden();
    thumb = thumb.bg(rgb(0x252D42));
    if let Some(picture) = item.and_then(|item| art_image(&item.art)) {
        thumb = thumb.child(picture.size_full().object_fit(ObjectFit::Cover));
    }
    let bar = div().h(px(4.)).rounded_full().bg(rgba(0xFFFFFF26)).child(
        div()
            .h_full()
            .w(relative(d.done as f32))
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
                .child(name),
        )
        .child(bar)
        .child(
            div()
                .text_size(px(12.))
                .text_color(rgb(TEXT_MUTED))
                .child(detail(d)),
        );
    let row = div()
        .px(px(12.))
        .py(px(8.))
        .flex()
        .items_center()
        .gap(px(12.));
    let row = row.child(thumb).child(text);
    match d.doing {
        Doing::Seeding => row.child(stop_button(index, d.info_hash.clone(), cx)),
        _ => row,
    }
}

/// „Oprește”: seed-ul se termină acum, nu după o oră.
fn stop_button(index: usize, info_hash: String, cx: &mut Context<Swell>) -> impl gpui::IntoElement {
    let stop = cx.listener(move |swell, _: &ClickEvent, _, cx| swell.stop_seeding(&info_hash, cx));
    div()
        .id(("stop-seed", index))
        .flex_none()
        .px(px(10.))
        .py(px(5.))
        .rounded_full()
        .bg(rgba(0xFFFFFF1A))
        .hover(|s| s.bg(rgba(0xFFFFFF33)))
        .cursor_pointer()
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(tr("Oprește"))
        .on_press(stop)
}
