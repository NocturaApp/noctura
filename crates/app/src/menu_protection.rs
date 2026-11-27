//! Meniul scutului: arată pe scurt dacă adresa IP e ascunsă și prin ce conexiune.
//! Textele sunt cele din ecranul Setări → Confidențialitate din design.

use gpui::{Context, Div, FontWeight, ParentElement, Styled, div, px, rgb, rgba};

use crate::icon::icon;
use crate::nav_menu::{divider, menu_item, panel};
use crate::theme::{SAFE, TEXT_MUTED};
use crate::top_nav::TopNav;

pub fn protection_panel(cx: &mut Context<TopNav>) -> Div {
    panel(340.)
        .child(status())
        .child(divider())
        .child(fact("Conexiunea", "WireGuard (wg0) · activă"))
        .child(fact("Dacă VPN-ul cade", "Totul se oprește"))
        .child(divider())
        .child(menu_item("Setări de confidențialitate", cx))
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
    // `flex_1` îi dă textului doar lățimea rămasă, ca să treacă pe rândul următor.
    let text = div()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(div().font_weight(FontWeight::BOLD).child("Ești protejat"))
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(0xB5EDE7))
                .child("Ceilalți utilizatori văd adresa VPN-ului, nu pe a ta."),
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
        .child(div().text_color(rgb(TEXT_MUTED)).child(label))
        .child(value)
}
