//! Pasul „Ai un VPN?”: o singură întrebare, cu două răspunsuri. Cine a încercat
//! versiunea veche (trei moduri, interfața VPN, kill switch, note despre DHT și
//! uTP) s-a speriat de ea, așa că aici rămân doar alegerea și urmarea ei, spuse
//! simplu. Interfața se găsește singură, kill switch-ul e pornit din oficiu, iar
//! proxy-ul și restul stau în Setări → Confidențialitate.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, Styled, div, px, relative, rgb,
};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::prefs::NetMode;
use crate::setup_heading::step_heading;
use crate::setup_parts::option_card;

/// Modul, răspunsul și ce înseamnă el, pe scurt.
const ANSWERS: [(NetMode, &str, &str); 2] = [
    (
        NetMode::Vpn,
        "Da, folosesc un VPN",
        "Noctura îl găsește singur. Filmele pornesc doar cu VPN-ul pornit, ca adresa ta să rămână ascunsă.",
    ),
    (
        NetMode::Direct,
        "Nu, mă conectez direct",
        "Merge imediat, fără nimic în plus. Ceilalți din rețeaua torrent îți văd adresa IP.",
    ),
];

pub fn network(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    let mut list = div().flex().flex_col().gap(px(10.));
    for (i, (mode, label, about)) in ANSWERS.into_iter().enumerate() {
        let on = noctura.prefs.net == mode;
        let pick = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
            noctura.prefs.net = mode;
            cx.notify();
        });
        list = list.child(option_card(on, label, "", about).id(("setup-net", i)).on_press(pick));
    }
    let later = div()
        .text_size(px(13.))
        .line_height(relative(1.5))
        .text_color(rgb(0x8A93AA))
        .child(tr(
            "Poți schimba oricând din Setări → Confidențialitate. Tot acolo pui un proxy SOCKS5, dacă ai unul.",
        ));
    div()
        .max_w(px(640.))
        .flex()
        .flex_col()
        .gap(px(20.))
        .child(step_heading(
            1,
            "Ai un VPN?",
            "Noctura merge și cu, și fără. Cu un VPN, ceilalți văd adresa VPN-ului, nu pe a ta.",
        ))
        .child(list)
        .child(later)
}
