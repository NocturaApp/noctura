//! Cât spațiu ocupă filmele și cât e liber pe disc, citite de motorul de torrent
//! pe un fir de fundal (`Swell::refresh_usage`). În modul „până la o limită” apar
//! și bara față de limită și pastilele cu care o schimbi; lângă ele, cât e liber,
//! pentru că limita nu poate depăși 90% din spațiu (PLAN.md, secțiunea 6).

use gpui::{ClickEvent, Context, Div, FontWeight, ParentElement, Styled, div, px, relative, rgb};
use swell_torrent::{GB, real_limit};

use crate::anim::fade_up;
use crate::chip::chip;
use crate::focus_press::OnPress;
use crate::lang::{Lang, current, tr};
use crate::prefs::CacheMode;
use crate::settings_parts::{AMBER, LINE, NOTE};
use crate::swell::Swell;
use crate::theme::{ACCENT, SURFACE, TEXT_MUTED};

/// Limitele din care se alege, între capetele glisorului din design (5–200 GB).
const LIMITS: [u32; 6] = [5, 10, 20, 50, 100, 200];

pub fn usage(swell: &Swell, cx: &mut Context<Swell>) -> Div {
    let limited = swell.prefs.cache == CacheMode::Limit;
    let limit = swell.prefs.cache_limit;
    // Până răspunde motorul (o fracțiune de secundă), cifrele sunt zero.
    let (used, free) = match &swell.cache_usage {
        Some(usage) => (usage.used, usage.free),
        None => (0, None),
    };
    let amount = match limited {
        true => tr("{folosit} din {limita} GB")
            .replace("{folosit}", &gb(used))
            .replace("{limita}", &limit.to_string()),
        false => gb(used),
    };
    let top = div()
        .flex()
        .justify_between()
        .gap(px(12.))
        .text_size(px(14.))
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .child(tr("Spațiu folosit pentru filme")),
        )
        .child(div().text_color(rgb(TEXT_MUTED)).child(amount));
    let note = tr(
        "Ce marchezi cu „Păstrează pe disc” nu se șterge. Istoricul rămâne chiar și după ce fișierele sunt șterse.",
    );
    let mut frame = div()
        .px(px(20.))
        .py(px(18.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .rounded(px(12.))
        .bg(rgb(SURFACE))
        .child(top);
    let shown_limit = match limited {
        true => Some(limit),
        false => None,
    };
    if let Some(free) = free {
        frame = frame.child(free_line(free, used, shown_limit));
    }
    // Bara și pastilele apar doar unde au sens; la celelalte moduri nu există limită.
    if limited {
        frame = frame.child(fade_up(
            "settings-limit",
            6.,
            limit_controls(used, limit, cx),
        ));
    }
    frame.child(div().text_size(px(13.)).text_color(rgb(NOTE)).child(note))
}

/// „Liber pe disc: 4,7 GB”, iar când discul e mai mic decât limita aleasă, și
/// cât pot ocupa de fapt filmele.
fn free_line(free: u64, used: u64, limit: Option<u32>) -> Div {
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

fn limit_controls(used: u64, limit: u32, cx: &mut Context<Swell>) -> Div {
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

/// Octeții ca GB cu o zecimală, cu virgulă în română („2,4 GB”).
pub fn gb(bytes: u64) -> String {
    let text = format!("{:.1} GB", bytes as f64 / GB as f64);
    match current() {
        Lang::Ro => text.replace('.', ","),
        Lang::En => text,
    }
}
