//! Meniul scutului: arată pe scurt dacă adresa IP e ascunsă și prin ce conexiune.
//! Citește aceeași stare ca semnul din player (`player_shield.rs`), deci scrie
//! „Ești protejat” doar când VPN-ul sau proxy-ul chiar merg acum.

use gpui::{Context, Div, FontWeight, ParentElement, Styled, div, px, rgb, rgba};

use crate::icon::icon;
use crate::lang::tr;
use crate::menu_protection_words::{connection_words, drop_words, status_words};
use crate::nav_menu::{divider, menu_item, panel};
use crate::noctura::Noctura;
use crate::player_shield::shield;
use crate::settings::SettingsTab;
use crate::settings_parts::{AMBER, AMBER_BG, CALM_BG, CALM_TEXT};
use crate::theme::{SAFE, TEXT_MUTED, WARN};

pub fn protection_panel(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    let now = shield(noctura);
    let route = &noctura.network.route;
    let mut el = panel(340.)
        .child(status(status_words(now, route)))
        .child(divider())
        .child(fact(tr("Conexiunea"), connection_words(now, route)));
    if let Some((label, value)) = drop_words(route, noctura.network.kill_switch) {
        el = el.child(fact(tr(label), tr(value).to_string()));
    }
    el.child(divider()).child(menu_item(
        "Setări de confidențialitate",
        |s, w, cx| s.open_settings(SettingsTab::Privacy, w, cx),
        cx,
    ))
}

fn status((title, about, safe): (&'static str, &'static str, bool)) -> Div {
    let (accent, back, text) = match safe {
        true => (SAFE, CALM_BG, CALM_TEXT),
        false => (WARN, AMBER_BG, AMBER),
    };
    let badge = div()
        .size(px(40.))
        .flex_none()
        .rounded_full()
        // Culoarea accentului cu transparență 15%, ca fundal al cercului.
        .bg(rgba((accent << 8) | 0x26))
        .flex()
        .items_center()
        .justify_center()
        .child(icon("shield", 20., accent));
    // `flex_1` îi dă textului lățimea rămasă, iar `min_w(0)` îl lasă să se îngusteze
    // sub lungimea frazei; fără el, rândul nu se rupe și textul iese din panou.
    let words = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(div().font_weight(FontWeight::BOLD).child(tr(title)))
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(text))
                .child(tr(about)),
        );
    div()
        .p(px(12.))
        .flex()
        .gap(px(12.))
        .rounded(px(8.))
        .bg(rgb(back))
        .child(badge)
        .child(words)
}

fn fact(label: &'static str, value: String) -> Div {
    div()
        .px(px(12.))
        .py(px(6.))
        .flex()
        .justify_between()
        .gap(px(12.))
        .text_size(px(13.))
        .child(div().flex_none().text_color(rgb(TEXT_MUTED)).child(label))
        .child(div().min_w(px(0.)).text_right().child(value))
}
