//! Meniul descărcărilor: torentele pornite de la deschiderea aplicației, din motor,
//! cu imaginea titlului, progresul și ce face fiecare acum (`downloads_words.rs`).
//! Un seed se poate opri de aici; un film din player îl eliberează playerul. Dedesubt,
//! cât ocupă cache-ul. Fără motor sau fără torente, meniul spune doar asta.

use gpui::{Context, Div, FontWeight, ParentElement, Styled, div, px, rgb};

use crate::downloads_words::active_count;
use crate::lang::tr;
use crate::menu_downloads_cache::cache_line;
use crate::menu_downloads_row::download_row;
use crate::nav_menu::{divider, menu_item, panel};
use crate::noctura::Noctura;
use crate::settings::SettingsTab;
use crate::theme::TEXT_MUTED;

pub fn downloads_panel(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    let downloads = noctura.downloads();
    let title = tr("Descărcări active · {}").replace("{}", &active_count(&downloads).to_string());
    let mut el = panel(360.).child(
        div()
            .px(px(12.))
            .py(px(8.))
            .font_weight(FontWeight::BOLD)
            .child(title),
    );
    if downloads.is_empty() {
        el = el.child(note(tr("Nicio descărcare de când ai deschis Noctura.")));
    }
    for (index, download) in downloads.iter().enumerate() {
        el = el.child(download_row(index, download, noctura, cx));
    }
    if let Some(line) = cache_line(noctura) {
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
