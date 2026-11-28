//! „Cum te conectezi”: cele trei moduri de rețea (VPN, proxy SOCKS5, direct) ca
//! opțiuni radio mari, iar sub ele ce trebuie completat pentru modul ales.
//! Detaliile apar animat la fiecare schimbare, ca ochiul să observe ce s-a schimbat.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled,
    Window, div, px, rgb,
};

use crate::anim::fade_up;
use crate::controls::radio;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::prefs::NetMode;
use crate::settings_mode_details::mode_details;
use crate::settings_parts::{RING, heading};
use crate::theme::{ACCENT, SURFACE, TEXT_MUTED};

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

pub fn connection(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let mut options = div().flex().flex_col().gap(px(10.));
    for (index, (mode, label, tag, about)) in MODES.iter().enumerate() {
        let on = noctura.prefs.net == *mode;
        options = options.child(mode_card(index, *mode, label, tag, about, on, cx));
    }
    let details = fade_up(
        ("settings-mode", noctura.settings.mode_turns),
        8.,
        mode_details(noctura, window, cx),
    );
    div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(heading("Cum te conectezi"))
        .child(options)
        .child(details)
}

fn mode_card(
    index: usize,
    mode: NetMode,
    label: &'static str,
    tag: &'static str,
    about: &'static str,
    on: bool,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let pick = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
        if noctura.prefs.net != mode {
            noctura.prefs.net = mode;
            noctura.settings.mode_turns += 1;
        }
        cx.notify();
    });
    let ring = match on {
        true => ACCENT,
        false => RING,
    };
    let title = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::BOLD)
                .child(tr(label)),
        )
        .child(
            div()
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(ACCENT))
                .child(tr(tag)),
        );
    let words = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(title)
        .child(
            div()
                .text_size(px(14.))
                .text_color(rgb(TEXT_MUTED))
                .child(tr(about)),
        );
    div()
        .id(("settings-mode-card", index))
        .px(px(20.))
        .py(px(18.))
        .flex()
        .items_start()
        .gap(px(16.))
        .rounded(px(12.))
        .border_2()
        .border_color(rgb(ring))
        .bg(rgb(SURFACE))
        .cursor_pointer()
        .on_press(pick)
        .child(div().pt(px(2.)).child(radio(on)))
        .child(words)
}
