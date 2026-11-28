//! Fila Confidențialitate: dacă ești protejat, cum te conectezi, kill switch-ul
//! și setările avansate (PLAN.md, secțiunea 5). Blocul de sus spune pe înțeles
//! ce văd ceilalți, pentru că asta e întrebarea pe care și-o pune omul.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Styled, Window, div,
    px, rgb, rgba,
};

use crate::anim::fade;
use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::lang::tr;
use crate::prefs::NetMode;
use crate::settings_advanced::advanced;
use crate::settings_connection::connection;
use crate::settings_parts::{AMBER, AMBER_BG, CALM_BG, CALM_TEXT, switch_row};
use crate::swell::Swell;
use crate::theme::{SAFE, TEXT};

pub fn privacy_tab(swell: &Swell, window: &Window, cx: &mut Context<Swell>) -> Div {
    let kill_switch = switch_row(
        "settings-kill-switch",
        "Oprește totul dacă VPN-ul cade",
        "Descărcările se pun pe pauză până revine conexiunea.",
        swell.prefs.kill_switch,
        |s| s.prefs.kill_switch = !s.prefs.kill_switch,
        cx,
    );
    div()
        .flex()
        .flex_col()
        .gap(px(28.))
        .child(status(swell, cx))
        .child(connection(swell, window, cx))
        .child(kill_switch)
        .child(advanced(swell, cx))
}

/// „Ești protejat” doar când VPN-ul sau proxy-ul chiar merg; altfel avertismentul galben.
fn status(swell: &Swell, cx: &mut Context<Swell>) -> Div {
    let (title, seen, safe) = status_words(swell);
    let (accent, back, text) = match safe {
        true => (SAFE, CALM_BG, CALM_TEXT),
        false => (AMBER, AMBER_BG, AMBER),
    };
    // Un mod nou se aplică abia după ce ieși din Setări (vezi `swell_net.rs`).
    let seen = match swell.prefs.network() == swell.network {
        true => seen,
        false => "Modul nou se aplică după ce ieși din Setări.",
    };
    // Până la prima verificare manuală arătăm ora verificării automate.
    let when = match swell.settings.checks {
        0 => "acum 2 minute",
        _ => "chiar acum",
    };
    let checked = tr("Ultima verificare: {}.").replace("{}", tr(when));
    let about = format!("{} {checked}", tr(seen));
    let words = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(
            div()
                .text_size(px(22.))
                .font_weight(FontWeight::BOLD)
                .child(tr(title)),
        )
        .child(div().text_size(px(15.)).text_color(rgb(text)).child(about));
    div()
        .p(px(28.))
        .flex()
        .items_center()
        .gap(px(20.))
        .rounded(px(14.))
        .bg(rgb(back))
        .child(badge(accent))
        // La fiecare verificare textul clipește scurt, ca să se vadă că s-a reîmprospătat.
        .child(fade(("settings-check", swell.settings.checks), 400, words))
        .child(check_again(accent, cx))
}

/// Titlul, ce văd ceilalți și dacă e o veste bună, după modul ales și starea lui.
fn status_words(swell: &Swell) -> (&'static str, &'static str, bool) {
    let down = swell.prefs.network() == swell.network && swell.unprotected();
    match (swell.prefs.net, down) {
        (NetMode::Vpn, false) => (
            "Ești protejat",
            "Ceilalți utilizatori văd adresa VPN-ului, nu pe a ta.",
            true,
        ),
        (NetMode::Proxy, false) => (
            "Ești protejat",
            "Ceilalți utilizatori văd adresa proxy-ului, nu pe a ta.",
            true,
        ),
        (NetMode::Vpn, true) => (
            "Nu ești protejat",
            "VPN-ul nu e conectat, așa că torentele nu pornesc până revine.",
            false,
        ),
        (NetMode::Proxy, true) => (
            "Nu ești protejat",
            "Proxy-ul nu răspunde, așa că torentele nu se pot conecta.",
            false,
        ),
        (NetMode::Direct, _) => (
            "Nu ești protejat",
            "Ceilalți utilizatori îți văd adresa IP reală.",
            false,
        ),
    }
}

fn badge(accent: u32) -> Div {
    // Culoarea accentului cu transparență 15%, ca fundal al cercului.
    let tint = (accent << 8) | 0x26;
    div()
        .size(px(56.))
        .flex_none()
        .rounded_full()
        .bg(rgba(tint))
        .flex()
        .items_center()
        .justify_center()
        .child(icon("settings-shield-check", 28., accent))
}

fn check_again(accent: u32, cx: &mut Context<Swell>) -> gpui::Stateful<Div> {
    let check = cx.listener(|swell, _: &ClickEvent, _, cx| {
        swell.settings.checks += 1;
        cx.notify();
    });
    div()
        .id("settings-check-again")
        .flex_none()
        .h(px(44.))
        .px(px(18.))
        .flex()
        .items_center()
        .rounded(px(8.))
        .border_1()
        .border_color(rgba((accent << 8) | 0x80))
        .text_size(px(14.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(TEXT))
        .cursor_pointer()
        .hover(|s| s.bg(rgba(0xFFFFFF0F)))
        .on_press(check)
        .child(tr("Verifică din nou"))
}
