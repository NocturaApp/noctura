//! Fila „Server acasă” din Setări: comutatorul care pornește serverul, adresa de
//! deschis pe telefon sau televizor, conturile pentru browser
//! (`settings_server_accounts.rs`), dispozitivele Noctura legate cu un cod
//! (`settings_devices.rs`) și legarea acestui dispozitiv de un server (`settings_sync.rs`).

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled,
    Window, div, px, rgb,
};

use crate::controls::{section_box, switch};
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::settings_devices::devices_section;
use crate::settings_parts::{AMBER, AMBER_BG, NOTE, heading};
use crate::settings_server_accounts::accounts_section;
use crate::settings_sync::sync_section;
use crate::theme::{ACCENT, TEXT_MUTED};

pub fn server_tab(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let mut tab = div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(heading("Server acasă"))
        .child(server_switch(noctura.prefs.server, cx));
    let server = &noctura.home_server;
    if server.running.is_some() {
        tab = tab.child(where_to_open(&server.addresses));
    }
    if let Some(error) = &server.error {
        tab = tab.child(failed(error));
    }
    tab = tab
        .child(note(
            "Merge doar în rețeaua din casă. Filmele vin prin motorul lui Noctura, pe drumul ales la Confidențialitate, deci aplicația trebuie să rămână deschisă.",
        ))
        .child(div().h(px(12.)))
        .child(accounts_section(noctura, window, cx));
    if server.running.is_some() {
        tab = tab
            .child(div().h(px(12.)))
            .child(devices_section(noctura, cx));
    }
    tab.child(div().h(px(12.)))
        .child(sync_section(noctura, window, cx))
}

/// Ca `switch_row`, dar pornirea serverului are nevoie de `cx`.
fn server_switch(on: bool, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let click = cx.listener(|noctura, _: &ClickEvent, _, cx| {
        noctura.flip_server(cx);
        cx.notify();
    });
    let title = div()
        .text_size(px(16.))
        .font_weight(FontWeight::BOLD)
        .child(tr("Pornește serverul de acasă"));
    let about = div().text_size(px(14.)).text_color(rgb(TEXT_MUTED)).child(tr(
        "Telefonul, televizorul sau alt laptop din casă văd filmele din istoricul tău, în browser. Fiecare intră cu contul lui și are istoricul lui.",
    ));
    // `min_w(0)`: altfel textul nu se rupe pe rânduri și împinge comutatorul afară.
    let text = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(title)
        .child(about);
    section_box()
        .id("settings-server-switch")
        .flex_row()
        .items_center()
        .gap(px(16.))
        .cursor_pointer()
        .on_press(click)
        .child(text)
        .child(switch(on))
}

fn where_to_open(addresses: &[String]) -> Div {
    let mut block = section_box().gap(px(8.)).child(
        div()
            .text_size(px(14.))
            .text_color(rgb(TEXT_MUTED))
            .child(tr("Deschide în browserul celuilalt dispozitiv:")),
    );
    if addresses.is_empty() {
        return block.child(note(
            "Nu găsesc rețeaua locală. Verifică Wi-Fi-ul sau cablul.",
        ));
    }
    for address in addresses {
        let line = div()
            .text_size(px(22.))
            .font_weight(FontWeight::BOLD)
            .text_color(rgb(ACCENT))
            .child(address.clone());
        block = block.child(line);
    }
    block
}

fn failed(error: &str) -> Div {
    let text = format!("{} {error}", tr("Serverul n-a pornit:"));
    div()
        .px(px(16.))
        .py(px(14.))
        .rounded(px(10.))
        .bg(rgb(AMBER_BG))
        .text_color(rgb(AMBER))
        .text_size(px(14.))
        .child(text)
}

pub fn note(text: &'static str) -> Div {
    div()
        .text_size(px(13.))
        .text_color(rgb(NOTE))
        .child(tr(text))
}
