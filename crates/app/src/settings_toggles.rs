//! Rândurile din panoul „Avansat”: DHT, PEX, descoperire locală, UPnP și, la
//! final, criptarea. În modul proxy, DHT și descoperirea locală ar trimite
//! pachete UDP pe lângă proxy, așa că le arătăm oprite și nu se pot porni.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div,
    px, rgb,
};

use crate::controls::switch;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::prefs::NetMode;
use crate::settings_encryption::encryption_row;
use crate::settings_parts::{LINE, NOTE};

pub fn advanced_panel(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    let prefs = &noctura.prefs;
    let proxy = prefs.net == NetMode::Proxy;
    div()
        .px(px(20.))
        .pb(px(8.))
        .flex()
        .flex_col()
        .child(toggle_row(
            0,
            "DHT",
            "Găsește surse fără tracker, dar te face vizibil întregii rețele.",
            prefs.dht,
            proxy,
            |s| s.prefs.dht = !s.prefs.dht,
            cx,
        ))
        .child(toggle_row(
            1,
            "PEX",
            "Sursele își trimit una alteia liste de alte surse.",
            prefs.pex,
            false,
            |s| s.prefs.pex = !s.prefs.pex,
            cx,
        ))
        .child(toggle_row(
            2,
            "Descoperire locală",
            "Caută surse în rețeaua ta de acasă.",
            prefs.lsd,
            proxy,
            |s| s.prefs.lsd = !s.prefs.lsd,
            cx,
        ))
        .child(toggle_row(
            3,
            "UPnP",
            "Deschide automat un port în router.",
            prefs.upnp,
            false,
            |s| s.prefs.upnp = !s.prefs.upnp,
            cx,
        ))
        .child(encryption_row(prefs.encryption, cx))
}

/// Un rând din panou. `blocked` înseamnă oprit de modul proxy: rândul e estompat
/// și click-ul nu schimbă nimic, dar alegerea veche rămâne pentru când ieși din proxy.
fn toggle_row(
    index: usize,
    label: &'static str,
    about: &'static str,
    on: bool,
    blocked: bool,
    flip: fn(&mut Noctura),
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let about = match blocked {
        true => format!("{} {}", tr(about), tr("Oprit de proxy.")),
        false => tr(about).to_string(),
    };
    let click = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
        if !blocked {
            flip(noctura);
            cx.notify();
        }
    });
    let words = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(
            div()
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(tr(label)),
        )
        .child(div().text_size(px(13.)).text_color(rgb(NOTE)).child(about));
    let row = div()
        .id(("settings-toggle", index))
        .py(px(14.))
        .flex()
        .items_center()
        .gap(px(16.))
        .border_t_1()
        .border_color(rgb(LINE))
        .on_press(click)
        .child(words)
        .child(switch(on && !blocked));
    match blocked {
        true => row.opacity(0.5),
        false => row.cursor_pointer(),
    }
}
