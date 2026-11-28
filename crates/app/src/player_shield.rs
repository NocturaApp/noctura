//! Semnul din colțul playerului: „Protejat” (turcoaz) doar când VPN-ul sau
//! proxy-ul chiar merg acum; altfel galben, cu motivul. N-ar fi cinstit să scriem
//! „Protejat” doar pentru că un mod a fost ales în Setări.

use gpui::{Div, ParentElement, Styled, div, px, rgb};
use noctura_torrent::{Protection, Route};

use crate::lang::tr;
use crate::noctura::Noctura;
use crate::theme::{SAFE, WARN};

#[derive(Clone, Copy)]
pub enum Shield {
    Protected,
    Direct,
    VpnDown,
    ProxyDown,
}

/// Starea de acum, aflată înainte de desen (playerul ține `Noctura` împrumutat).
pub fn shield(noctura: &Noctura) -> Shield {
    match (noctura.protection(), &noctura.network.route) {
        (Protection::Protected, _) => Shield::Protected,
        (_, Route::Direct) => Shield::Direct,
        (_, Route::Socks5(_)) => Shield::ProxyDown,
        (_, Route::Interface(_)) => Shield::VpnDown,
    }
}

/// Punctul colorat și textul, lipite de marginea dreaptă.
pub fn badge(shield: Shield) -> Div {
    let (dot, text, label) = match shield {
        Shield::Protected => (SAFE, 0xC8F4EF, "Protejat"),
        Shield::Direct => (WARN, 0xFBE3B5, "Fără VPN"),
        Shield::VpnDown => (WARN, 0xFBE3B5, "VPN deconectat"),
        Shield::ProxyDown => (WARN, 0xFBE3B5, "Proxy indisponibil"),
    };
    div()
        .ml_auto()
        .flex()
        .items_center()
        .gap(px(8.))
        .text_size(px(13.))
        .text_color(rgb(text))
        .child(div().size(px(8.)).rounded_full().bg(rgb(dot)))
        .child(tr(label))
}
