//! Calitatea imaginii, în fila „Redare” din Setări: ce caută „Redă” și cu ce
//! se deschide lista de variante a unui film. „Automată” o alege după ecran și
//! după spațiul liber de pe disc (`quality.rs`) și spune ce a ales acum.

use gpui::{ClickEvent, Context, Div, ParentElement, Styled, div, px, rgb};

use crate::chip::chip;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::quality::step_name;
use crate::settings_parts::{NOTE, heading};
use crate::swell::Swell;

/// 0 e „Automată”; restul sunt treptele din `quality.rs`.
const CHOICES: [u32; 5] = [0, 2160, 1080, 720, 480];

pub fn quality_section(swell: &Swell, cx: &mut Context<Swell>) -> Div {
    let mut row = div().flex().flex_wrap().gap(px(10.));
    for choice in CHOICES {
        let label = match choice {
            0 => tr("Automată").to_string(),
            step => step_name(step),
        };
        let pick = cx.listener(move |swell, _: &ClickEvent, _, cx| {
            swell.prefs.quality = choice;
            cx.notify();
        });
        let chosen = swell.prefs.quality == choice;
        row = row.child(chip(("settings-quality", choice as usize), label, chosen).on_press(pick));
    }
    let note = tr("Automată înseamnă acum {}: după ecranul tău și spațiul liber de pe disc. Un film 4K are 15–25 GB, unul 1080p 2–5 GB. În fereastra unui film poți alege oricând altă calitate.")
        .replace("{}", &step_name(swell.preferred_quality_auto()));
    div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(heading("Calitatea imaginii"))
        .child(row)
        .child(div().text_size(px(13.)).text_color(rgb(NOTE)).child(note))
}
