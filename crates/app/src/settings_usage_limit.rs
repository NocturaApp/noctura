//! Rândurile de sub cifra „Spațiu folosit”: cât e liber pe disc și, în modul
//! „până la o limită”, bara față de limită și pastilele cu care o schimbi.
//! Separat de `settings_usage.rs`, ca blocul să se citească de sus în jos.

use std::path::Path;

use gpui::{Canvas, ClickEvent, Context, Div, ParentElement, Styled, canvas, div, fill, px, rgb};
use noctura_torrent::{GB, real_limit};

use crate::chip::chip;
use crate::disk_name::external_disk;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::settings_parts::{AMBER, LINE};
use crate::settings_usage::gb;
use crate::theme::{ACCENT, TEXT_MUTED};
use crate::this_computer::on_this_computer;

/// Limitele din care se alege, între capetele glisorului din design (5–200 GB).
const LIMITS: [u32; 6] = [5, 10, 20, 50, 100, 200];

/// „Liber pe „One Touch”: 4,7 GB”, iar când discul e mai mic decât limita aleasă, și
/// cât pot ocupa de fapt filmele.
pub fn free_line(free: u64, used: u64, limit: Option<u32>, folder: &Path) -> Div {
    let mut text = match external_disk(folder) {
        Some(disk) => tr("Liber pe „{disc}”: {}").replace("{disc}", &disk),
        None => on_this_computer(tr("Liber pe Mac: {}")),
    }
    .replace("{}", &gb(free));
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

/// Bara desenată direct, din locul pe care îl primește. Cu o umplutură în
/// procente GPUI o așeza aici cu lățimea zero și bara părea mereu goală.
fn usage_bar(part: f32, color: u32) -> Canvas<()> {
    let paint = move |bounds: gpui::Bounds<gpui::Pixels>,
                      _: (),
                      window: &mut gpui::Window,
                      _: &mut gpui::App| {
        window.paint_quad(fill(bounds, rgb(LINE)).corner_radii(px(4.)));
        let mut done = bounds;
        done.size.width = bounds.size.width * part;
        window.paint_quad(fill(done, rgb(color)).corner_radii(px(4.)));
    };
    canvas(|_, _, _| {}, paint).w_full().h(px(8.))
}

pub fn limit_controls(used: u64, limit: u32, cx: &mut Context<Noctura>) -> Div {
    let chosen = limit as u64 * GB;
    let full = used >= chosen;
    let part = (used as f32 / chosen as f32).min(1.);
    // Peste limită bara devine galbenă: la următorul film pleacă cele mai vechi.
    let color = match full {
        true => AMBER,
        false => ACCENT,
    };
    let bar = usage_bar(part, color);
    let mut pills = div().flex().flex_wrap().gap(px(8.));
    for size in LIMITS {
        let pick = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
            noctura.prefs.cache_limit = size;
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
