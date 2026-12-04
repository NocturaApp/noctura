//! Ultimul pas: rezumatul alegerilor, ca utilizatorul să le vadă o dată înainte
//! de „Intră în Noctura”. Rândurile apar pe rând; conexiunea directă e marcată cu
//! galben, fiindcă e singura alegere care îi lasă adresa IP la vedere.

use gpui::{Div, FontWeight, ParentElement, SharedString, Styled, div, px, rgb, rgba};

use crate::anim::fade_up_after;
use crate::goal::{GOALS, Goal};
use crate::icon::icon;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::prefs::{CacheMode, NetMode};
use crate::setup::STEPS;
use crate::setup_heading::step_heading;
use crate::theme::{SAFE, SURFACE, TEXT_MUTED};

pub fn summary(noctura: &Noctura) -> Div {
    let prefs = &noctura.prefs;
    let turn = noctura.setup.turn;
    let (connection, safe) = match prefs.net {
        // Interfața goală înseamnă „găsită singură”; nu arătăm paranteze goale.
        NetMode::Vpn if prefs.interface.text.is_empty() => (tr("Prin VPN").to_string(), true),
        NetMode::Vpn => (
            format!("{} ({})", tr("Prin VPN"), prefs.interface.text),
            true,
        ),
        NetMode::Proxy => (
            format!("{} ({})", tr("Prin proxy SOCKS5"), prefs.proxy.text),
            true,
        ),
        NetMode::Direct => (tr("Direct: adresa IP e vizibilă").to_string(), false),
    };
    let kill = match (prefs.net, prefs.kill_switch) {
        (NetMode::Vpn, true) => "Totul se oprește",
        (NetMode::Vpn, false) => "Descărcările continuă",
        _ => "Nu se aplică",
    };
    let cache = match prefs.cache {
        CacheMode::AfterWatch => tr("Se șterg după ce le vezi").to_string(),
        CacheMode::Limit => {
            tr("Păstrate până la {} GB").replace("{}", &prefs.cache_limit.to_string())
        }
        CacheMode::KeepAll => tr("Păstrate toate").to_string(),
    };
    let mut on = 0;
    for source in &prefs.sources {
        if source.enabled {
            on += 1;
        }
    }
    let rows = [
        ("Conexiunea", connection, safe),
        ("Dacă VPN-ul cade", tr(kill).to_string(), true),
        ("Filmele văzute", cache, true),
        ("Folderul", prefs.cache_folder.text.clone(), true),
        (
            "Surse pornite",
            tr("{pornite} din {total}")
                .replace("{pornite}", &on.to_string())
                .replace("{total}", &prefs.sources.len().to_string()),
            true,
        ),
        ("Calitatea", tr(goal_label(prefs.goal)).to_string(), true),
    ];

    let mut list = div().flex().flex_col().gap(px(8.));
    for (i, (label, value, ok)) in rows.into_iter().enumerate() {
        let delay = 120 + 90 * i as u64;
        let id = SharedString::from(format!("setup-sum-{i}-{turn}"));
        list = list.child(fade_up_after(id, delay, row(label, value, ok)));
    }
    div()
        .max_w(px(640.))
        .flex()
        .flex_col()
        .gap(px(20.))
        .child(step_heading(
            STEPS - 1,
            "Gata",
            "Așa e configurat Noctura. Poți schimba orice oricând din Setări.",
        ))
        .child(list)
}

fn row(label: &'static str, value: String, ok: bool) -> Div {
    let (mark, color) = match ok {
        true => ("check", SAFE),
        false => ("setup-warning", 0xF5C46B),
    };
    div()
        .px(px(20.))
        .py(px(14.))
        .flex()
        .items_center()
        .gap(px(14.))
        .rounded(px(12.))
        .bg(rgb(SURFACE))
        .child(
            div()
                .size(px(30.))
                .flex_none()
                .rounded_full()
                .bg(rgba(0xFFFFFF0F))
                .flex()
                .items_center()
                .justify_center()
                .child(icon(mark, 16., color)),
        )
        .child(
            div()
                .w(px(170.))
                .flex_none()
                .text_size(px(14.))
                .text_color(rgb(TEXT_MUTED))
                .child(tr(label)),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(value),
        )
}

/// Titlul alegerii din pasul „Calitatea”, ca pe card.
fn goal_label(goal: Goal) -> &'static str {
    for text in &GOALS {
        if text.goal == goal {
            return text.label;
        }
    }
    ""
}
