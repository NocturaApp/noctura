//! Rândurile din panoul „Avansat”: DHT, PEX, descoperire locală, UPnP și criptarea.
//! Fiecare comutator arată ce face motorul chiar acum (`noctura_torrent::network`),
//! nu doar o alegere: DHT merge doar prin VPN, iar prin proxy DHT și descoperirea
//! locală ar trimite UDP pe lângă el. PEX, UPnP și criptarea nu se pot schimba în
//! librqbit 9.1, așa că le arătăm fixe, cu motivul dedesubt.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div,
    px, rgb,
};

use crate::controls::switch;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::prefs::NetMode;
use crate::settings_parts::{LINE, NOTE};

pub fn advanced_panel(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    let prefs = &noctura.prefs;
    let vpn = prefs.net == NetMode::Vpn;
    let proxy = prefs.net == NetMode::Proxy;
    let dht_note = match prefs.net {
        NetMode::Vpn => None,
        NetMode::Proxy => Some("Oprit de proxy."),
        NetMode::Direct => Some("Merge doar prin VPN."),
    };
    let lsd_note = match proxy {
        true => Some("Oprit de proxy."),
        false => None,
    };
    let dht_flip: Option<fn(&mut Noctura)> = match vpn {
        true => Some(|s| s.prefs.dht = !s.prefs.dht),
        false => None,
    };
    let lsd_flip: Option<fn(&mut Noctura)> = match proxy {
        true => None,
        false => Some(|s| s.prefs.lsd = !s.prefs.lsd),
    };
    let dht_about = "Găsește mai multe surse. Rețeaua vede doar adresa VPN-ului.";
    let pex_about = "Sursele își trimit una alteia liste de alte surse.";
    let lsd_about = "Caută surse în rețeaua ta de acasă.";
    let upnp_about = "Deschide automat un port în router.";
    let upnp_note = "Noctura nu primește conexiuni, deci nu deschide porturi.";
    let crypt_about = "Motorul nu criptează legăturile cu peers. Prin VPN, furnizorul de internet nu vede traficul.";
    div()
        .px(px(20.))
        .pb(px(8.))
        .flex()
        .flex_col()
        .child(row(
            0,
            "DHT",
            about(dht_about, dht_note),
            prefs.dht && vpn,
            dht_flip,
            cx,
        ))
        .child(row(
            1,
            "PEX",
            about(pex_about, Some("Motorul nu îl poate opri.")),
            true,
            None,
            cx,
        ))
        .child(row(
            2,
            "Descoperire locală",
            about(lsd_about, lsd_note),
            prefs.lsd && !proxy,
            lsd_flip,
            cx,
        ))
        .child(row(
            3,
            "UPnP",
            about(upnp_about, Some(upnp_note)),
            false,
            None,
            cx,
        ))
        .child(row(
            4,
            "Criptarea protocolului",
            about(crypt_about, None),
            false,
            None,
            cx,
        ))
}

/// Textul de sub nume, cu motivul pentru care rândul nu se poate schimba acum.
fn about(text: &'static str, note: Option<&'static str>) -> String {
    match note {
        Some(note) => format!("{} {}", tr(text), tr(note)),
        None => tr(text).to_string(),
    }
}

/// Un rând din panou, cu comutatorul în starea reală. Fără `flip` rândul e fix:
/// estompat, iar click-ul nu schimbă nimic. Alegerea veche rămâne pentru când
/// schimbi modul de rețea.
fn row(
    index: usize,
    label: &'static str,
    about: String,
    on: bool,
    flip: Option<fn(&mut Noctura)>,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let fixed = flip.is_none();
    let click = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
        if let Some(flip) = flip {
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
        .child(switch(on));
    match fixed {
        true => row.opacity(0.5),
        false => row.cursor_pointer(),
    }
}
