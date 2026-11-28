//! Meniul scutului: arată pe scurt dacă adresa IP e ascunsă și prin ce conexiune.
//! Textele sunt cele din ecranul Setări → Confidențialitate din design.
//! TODO(PLAN.md, secțiunea 5): textele sunt încă cele din design („Ești protejat”,
//! wg0 activă); trebuie să citească starea reală, ca `player_shield.rs` și fila
//! Confidențialitate, iar punctul din `top_nav_actions.rs` la fel.

use gpui::{Context, Div, FontWeight, ParentElement, Styled, div, px, rgb, rgba};

use crate::icon::icon;
use crate::lang::tr;
use crate::nav_menu::{divider, menu_item, panel};
use crate::settings::SettingsTab;
use crate::swell::Swell;
use crate::theme::{SAFE, TEXT_MUTED};

pub fn protection_panel(cx: &mut Context<Swell>) -> Div {
    panel(340.)
        .child(status())
        .child(divider())
        .child(fact("Conexiunea", "WireGuard (wg0) · activă"))
        .child(fact("Dacă VPN-ul cade", "Totul se oprește"))
        .child(divider())
        .child(menu_item(
            "Setări de confidențialitate",
            |s, w, cx| s.open_settings(SettingsTab::Privacy, w, cx),
            cx,
        ))
}

fn status() -> Div {
    let badge = div()
        .size(px(40.))
        .flex_none()
        .rounded_full()
        .bg(rgba(0x4FD1C526))
        .flex()
        .items_center()
        .justify_center()
        .child(icon("shield", 20., SAFE));
    // `flex_1` îi dă textului lățimea rămasă, iar `min_w(0)` îl lasă să se îngusteze
    // sub lungimea frazei; fără el, rândul nu se rupe și textul iese din panou.
    let text = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(
            div()
                .font_weight(FontWeight::BOLD)
                .child(tr("Ești protejat")),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(0xB5EDE7))
                .child(tr("Ceilalți utilizatori văd adresa VPN-ului, nu pe a ta.")),
        );
    div()
        .p(px(12.))
        .flex()
        .gap(px(12.))
        .rounded(px(8.))
        .bg(rgb(0x0E2228))
        .child(badge)
        .child(text)
}

fn fact(label: &'static str, value: &'static str) -> Div {
    div()
        .px(px(12.))
        .py(px(6.))
        .flex()
        .justify_between()
        .text_size(px(13.))
        .child(div().text_color(rgb(TEXT_MUTED)).child(tr(label)))
        .child(tr(value))
}
