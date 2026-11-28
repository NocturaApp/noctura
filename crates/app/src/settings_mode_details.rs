//! Ce se completează sub modul de conectare ales: interfața VPN, adresa
//! proxy-ului sau, pentru modul direct, doar avertismentul că IP-ul se vede.

use gpui::{Context, Div, ParentElement, Styled, Window, div, px, rgb};

use crate::lang::tr;
use crate::noctura::Noctura;
use crate::prefs::NetMode;
use crate::settings_parts::{field_block, warning};
use crate::text_input::text_field;
use crate::theme::SURFACE;

/// Sub opțiuni: interfața VPN, adresa proxy-ului sau avertismentul pentru modul direct.
pub fn mode_details(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let prefs = &noctura.prefs;
    match prefs.net {
        NetMode::Vpn => {
            let field = text_field(
                "settings-interface",
                &prefs.interface,
                tr("Automat (VPN-ul pornit)"),
                |s| &mut s.prefs.interface,
                window,
                cx,
            );
            let note = "Lasă câmpul gol și Noctura folosește VPN-ul pornit, oricare ar fi. Scrie o interfață (de exemplu utun4) doar dacă vrei una anume.";
            field_block(
                "Conexiunea VPN",
                field.h(px(48.)).bg(rgb(SURFACE)),
                Some(note),
            )
        }
        NetMode::Proxy => {
            let field = text_field(
                "settings-proxy",
                &prefs.proxy,
                tr("socks5://gazdă:1080"),
                |s| &mut s.prefs.proxy,
                window,
                cx,
            );
            let note = "În acest mod oprim DHT și uTP, care ar ocoli proxy-ul. Trackerele UDP din torrent pot vedea totuși adresa ta reală (o limită a motorului).";
            field_block(
                "Adresa proxy-ului",
                field.h(px(48.)).bg(rgb(SURFACE)),
                Some(note),
            )
        }
        NetMode::Direct => div().child(warning(
            "Fără VPN, ceilalți utilizatori îți văd adresa IP reală.",
        )),
    }
}
