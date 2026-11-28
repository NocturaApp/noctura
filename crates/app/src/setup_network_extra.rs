//! Partea de sub lista de moduri din pasul „Protecția IP”: câmpul interfeței
//! VPN și kill switch-ul, adresa proxy-ului sau avertismentul pentru conexiunea
//! directă. E separată ca fiecare fișier să rămână scurt.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, Styled, Window, div, px, relative,
    rgb,
};

use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::prefs::NetMode;
use crate::setup_parts::{field_label, switch_row};
use crate::text_input::text_field;

pub fn extra(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let column = div().flex().flex_col().gap(px(10.));
    match noctura.prefs.net {
        NetMode::Vpn => {
            let field = text_field(
                "setup-interface",
                &noctura.prefs.interface,
                tr("Automat (VPN-ul pornit)"),
                |s| &mut s.prefs.interface,
                window,
                cx,
            );
            let flip = cx.listener(|noctura, _: &ClickEvent, _, cx| {
                noctura.prefs.kill_switch = !noctura.prefs.kill_switch;
                cx.notify();
            });
            let kill = switch_row(
                noctura.prefs.kill_switch,
                "Oprește torentele dacă VPN-ul cade",
                "Descărcările se pun pe pauză până revine conexiunea.",
            )
            .id("setup-kill")
            .on_press(flip);
            column
                .child(field_label("Interfața VPN"))
                .child(field)
                .child(div().h(px(6.)))
                .child(kill)
        }
        NetMode::Proxy => {
            let field = text_field(
                "setup-proxy",
                &noctura.prefs.proxy,
                "socks5://127.0.0.1:1080",
                |s| &mut s.prefs.proxy,
                window,
                cx,
            );
            column
                .child(field_label("Adresa proxy-ului"))
                .child(field)
                .child(note(
                    "În acest mod oprim DHT și uTP, care ar ocoli proxy-ul. Trackerele UDP din torrent pot vedea totuși adresa ta reală (o limită a motorului).",
                ))
        }
        NetMode::Direct => column.child(warning()),
    }
}

fn note(text: &'static str) -> Div {
    div()
        .text_size(px(13.))
        .line_height(relative(1.5))
        .text_color(rgb(0x8A93AA))
        .child(tr(text))
}

fn warning() -> Div {
    div()
        .px(px(16.))
        .py(px(14.))
        .flex()
        .items_center()
        .gap(px(12.))
        .rounded(px(10.))
        .bg(rgb(0x2A1E10))
        .text_size(px(14.))
        .text_color(rgb(0xF5C46B))
        .child(icon("setup-warning", 20., 0xF5C46B))
        .child(div().flex_1().min_w(px(0.)).child(tr(
            "Fără VPN, ceilalți utilizatori îți văd adresa IP reală.",
        )))
}
