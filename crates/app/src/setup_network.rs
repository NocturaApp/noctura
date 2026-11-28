//! Pasul „Protecția IP”: cum te conectezi (VPN, proxy SOCKS5 sau direct),
//! câmpul potrivit modului ales și kill switch-ul. Textele sunt cele din
//! Setări → Confidențialitate, ca utilizatorul să le recunoască mai târziu.

use gpui::{ClickEvent, Context, Div, InteractiveElement, ParentElement, Styled, Window, div, px};

use crate::anim::fade_up;
use crate::focus_press::OnPress;
use crate::noctura::Noctura;
use crate::prefs::NetMode;
use crate::setup_heading::step_heading;
use crate::setup_network_extra::extra;
use crate::setup_parts::option_card;

/// Modul, numele, eticheta și explicația fiecărei opțiuni.
const MODES: [(NetMode, &str, &str, &str); 3] = [
    (
        NetMode::Vpn,
        "Prin VPN",
        "Recomandat",
        "Torentele trec doar prin VPN-ul ales. Cât e oprit, catalogul și imaginile se încarcă direct.",
    ),
    (
        NetMode::Proxy,
        "Prin proxy SOCKS5",
        "",
        "Pentru cine are deja un proxy. Unele funcții se opresc automat.",
    ),
    (
        NetMode::Direct,
        "Direct",
        "",
        "Cel mai simplu, dar adresa ta IP e vizibilă.",
    ),
];

pub fn network(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let mut list = div().flex().flex_col().gap(px(10.));
    for (i, (mode, label, tag, about)) in MODES.into_iter().enumerate() {
        let on = noctura.prefs.net == mode;
        let pick = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
            noctura.prefs.net = mode;
            cx.notify();
        });
        list = list.child(
            option_card(on, label, tag, about)
                .id(("setup-net", i))
                .on_press(pick),
        );
    }
    // Partea de dedesubt se schimbă cu modul; `id`-ul nou o face să apară lin.
    let index: usize = match noctura.prefs.net {
        NetMode::Vpn => 0,
        NetMode::Proxy => 1,
        NetMode::Direct => 2,
    };
    let below = fade_up(("setup-net-extra", index), 10., extra(noctura, window, cx));

    div()
        .max_w(px(640.))
        .flex()
        .flex_col()
        .gap(px(20.))
        .child(step_heading(
            1,
            "Protecția IP",
            "Alege cum te conectezi. Prin VPN, ceilalți utilizatori văd adresa VPN-ului, nu pe a ta.",
        ))
        .child(list)
        .child(below)
}
