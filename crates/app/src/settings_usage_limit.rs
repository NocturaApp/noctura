//! Rândurile de sub cifra „Spațiu folosit”: cât e liber pe disc și, în modul
//! „până la o limită”, bara față de limită și pastilele cu care o schimbi.
//! Separat de `settings_usage.rs`, ca blocul să se citească de sus în jos.

use gpui::{ClickEvent, Context, Div, ParentElement, Styled, div, px, relative, rgb};
use swell_torrent::{GB, real_limit};

use crate::chip::chip;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::settings_parts::{AMBER, LINE};
use crate::settings_usage::gb;
use crate::swell::Swell;
use crate::theme::{ACCENT, TEXT_MUTED};

/// Limitele din care se alege, între capetele glisorului din design (5–200 GB).
const LIMITS: [u32; 6] = [5, 10, 20, 50, 100, 200];

/// „Liber pe disc: 4,7 GB”, iar când discul e mai mic decât limita aleasă, și
/// cât pot ocupa de fapt filmele.
pub fn free_line(free: u64, used: u64, limit: Option<u32>) -> Div {
    let mut text = tr("Liber pe disc: {}").replace("{}", &gb(free));
    if let Some(limit) = limit {
        let chosen = limit as u64 * GB;
        let real = real_limit(chosen, used, free);
        if real < chosen {
            text.push_str(" · ");
            text.push_str(
                &tr("filmele pot ocupa cel mult {}, 90% din spațiu").replace("{}", &gb(real)),
            );
        }
    }
    div()
        .text_size(px(13.))
        .text_color(rgb(TEXT_MUTED))
        .child(text)
}

pub fn limit_controls(used: u64, limit: u32, cx: &mut Context<Swell>) -> Div {
    let chosen = limit as u64 * GB;
    let full = used >= chosen;
    let fill = (used as f32 / chosen as f32).min(1.);
    // Peste limită bara devine galbenă: la următorul film pleacă cele mai vechi.
    let color = match full {
        true => AMBER,
        false => ACCENT,
    };
    let bar = div().h(px(8.)).rounded_full().bg(rgb(LINE)).child(
        div()
            .h_full()
            .w(relative(fill))
            .rounded_full()
            .bg(rgb(color)),
    );
    let mut pills = div().flex().flex_wrap().gap(px(8.));
    for size in LIMITS {
        let pick = cx.listener(move |swell, _: &ClickEvent, _, cx| {
            swell.prefs.cache_limit = size;
            cx.notify();
        });
        let label = format!("{size} GB");
        pills = pills
            .child(chip(("settings-limit", size as usize), label, size == limit).on_press(pick));
    }
    let controls = div().flex().flex_col().gap(px(12.)).child(bar).child(pills);
    match full {
        true => controls.child(div().text_size(px(13.)).text_color(rgb(AMBER)).child(tr(
            "Limita e mai mică decât ce ai acum: cele mai vechi filme se vor șterge.",
        ))),
        false => controls,
    }
}
