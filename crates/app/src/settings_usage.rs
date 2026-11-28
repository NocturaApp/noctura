//! Cât spațiu ocupă filmele și, în modul „până la o limită”, bara față de
//! limită și pastilele cu care o schimbi. Spațiul folosit e deocamdată cel din
//! design; îl va da cache-ul adevărat când există.

use gpui::{
    ClickEvent, Context, Div, FontWeight, ParentElement, StatefulInteractiveElement, Styled, div,
    px, relative, rgb,
};

use crate::anim::fade_up;
use crate::chip::chip;
use crate::lang::tr;
use crate::prefs::CacheMode;
use crate::settings_parts::{AMBER, LINE, NOTE};
use crate::swell::Swell;
use crate::theme::{ACCENT, SURFACE, TEXT_MUTED};

const USED_GB: f32 = 12.4;
const USED_TEXT: &str = "12,4 GB";
/// Limitele din care se alege, între capetele glisorului din design (5–200 GB).
const LIMITS: [u32; 6] = [5, 10, 20, 50, 100, 200];

pub fn usage(swell: &Swell, cx: &mut Context<Swell>) -> Div {
    let limited = swell.prefs.cache == CacheMode::Limit;
    let limit = swell.prefs.cache_limit;
    let amount = match limited {
        true => tr("{folosit} din {limita} GB")
            .replace("{folosit}", tr(USED_TEXT))
            .replace("{limita}", &limit.to_string()),
        false => tr(USED_TEXT).to_string(),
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
    let frame = div()
        .px(px(20.))
        .py(px(18.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .rounded(px(12.))
        .bg(rgb(SURFACE))
        .child(top);
    let frame = match limited {
        // Bara și pastilele apar doar unde au sens; la celelalte moduri nu există limită.
        true => frame.child(fade_up("settings-limit", 6., limit_controls(limit, cx))),
        false => frame,
    };
    frame.child(div().text_size(px(13.)).text_color(rgb(NOTE)).child(note))
}

fn limit_controls(limit: u32, cx: &mut Context<Swell>) -> Div {
    let full = USED_GB >= limit as f32;
    let fill = (USED_GB / limit as f32).min(1.);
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
            .child(chip(("settings-limit", size as usize), label, size == limit).on_click(pick));
    }
    let controls = div().flex().flex_col().gap(px(12.)).child(bar).child(pills);
    match full {
        true => controls.child(div().text_size(px(13.)).text_color(rgb(AMBER)).child(tr(
            "Limita e mai mică decât ce ai acum: cele mai vechi filme se vor șterge.",
        ))),
        false => controls,
    }
}
