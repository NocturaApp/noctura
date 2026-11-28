//! Panoul „Detalii stream”, deschis din butonul cu bare: de unde vine filmul, cât
//! e pregătit înainte și cum e protejată conexiunea. Cifrele sunt reale: „Pregătit
//! înainte” vine de la mpv, iar peers, viteza și cât s-a descărcat vin din torrent.

use gpui::{
    Div, FontWeight, InteractiveElement, ParentElement, Styled, Window, div, px, rgb, rgba,
};
use noctura_torrent::Stats;

use crate::lang::tr;
use crate::player::PlayerState;
use crate::player_stats_values::{downloaded, provider, quality, seeders};
use crate::theme::TEXT_MUTED;

/// Lățimea dorită a panoului și distanța minimă față de marginea ferestrei.
const WIDTH: f32 = 320.;
const EDGE: f32 = 32.;
const NARROW_EDGE: f32 = 16.;

/// `live` sunt cifrele torrentului, citite chiar acum; `None` la un link direct.
pub fn stats_panel(state: &PlayerState, live: Option<Stats>, window: &Window) -> Div {
    let ahead = format!("{:.0}", state.ready_ahead());
    let ahead = tr("{} s").replace("{}", &ahead);
    // Pe ferestre înguste panoul se strânge, ca să nu iasă din ecran.
    let window_width = f32::from(window.viewport_size().width);
    let edge = match window_width >= WIDTH + 2. * EDGE {
        true => EDGE,
        false => NARROW_EDGE,
    };
    let width = WIDTH.min(window_width - 2. * edge).max(0.);

    div()
        .occlude()
        .absolute()
        .right(px(edge))
        .bottom(px(150.))
        .w(px(width))
        .p(px(20.))
        .rounded(px(12.))
        .bg(rgba(0x111626F2))
        .flex()
        .flex_col()
        .gap(px(12.))
        .text_size(px(14.))
        .child(stat("Calitate", quality(state, &live)))
        .child(stat("Pregătit înainte", ahead))
        .child(stat("Descărcat", downloaded(&live)))
        .child(stat("Furnizor", provider(state)))
        .child(stat("Seederi conectați", seeders(&live)))
        .child(stat("Trimis altora", tr("limitat la 1 MB/s").to_string()))
        // Modul de rețea e încă „direct” (PLAN.md, secțiunea 5): o spunem deschis.
        .child(stat("Conexiune", tr("Directă · fără VPN").to_string()))
        .child(legend())
}

/// Un rând „etichetă … valoare”, cu valoarea aliniată la dreapta. `min_w(0)` lasă
/// coloanele să se strângă sub lățimea textului, așa că textul lung trece pe
/// rândul următor în loc să iasă din panou.
fn stat(label: &'static str, value: String) -> Div {
    div()
        .flex()
        .gap(px(12.))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .text_color(rgb(0x8A93AA))
                .child(tr(label)),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_right()
                .child(value),
        )
}

/// Explică porțiunile mai deschise de pe bara de progres.
fn legend() -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .pt(px(10.))
        .border_t_1()
        .border_color(rgb(0x2A3247))
        .text_size(px(12.))
        .text_color(rgb(TEXT_MUTED))
        .child(
            div()
                .flex_none()
                .w(px(16.))
                .h(px(4.))
                .rounded_full()
                .bg(rgba(0xFFFFFF80)),
        )
        .child(div().flex_1().min_w(px(0.)).child(tr(
            "Pe bara de progres: părți descărcate, poți sări acolo instant",
        )))
}
