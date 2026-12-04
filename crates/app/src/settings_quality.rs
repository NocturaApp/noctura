//! Calitatea imaginii, în fila „Redare” din Setări: întâi ce contează mai mult
//! (pornire ușoară sau cea mai bună imagine, `goal_cards.rs`), apoi treapta pe
//! care o caută „Redă” și cu care se deschide lista de variante a unui film. „Automată” o alege după ecran și
//! după spațiul liber de pe disc (`quality.rs`) și spune ce a ales acum.

use gpui::{ClickEvent, Context, Div, ParentElement, Styled, div, px, rgb};

use crate::chip::chip;
use crate::focus_press::OnPress;
use crate::goal_cards::goal_cards;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::quality::step_name;
use crate::settings_parts::{NOTE, heading};

/// 0 e „Automată”; restul sunt treptele din `quality.rs`.
const CHOICES: [u32; 5] = [0, 2160, 1080, 720, 480];

pub fn quality_section(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    let mut row = div().flex().flex_wrap().gap(px(10.));
    for choice in CHOICES {
        let label = match choice {
            0 => tr("Automată").to_string(),
            step => step_name(step),
        };
        let pick = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
            noctura.prefs.quality = choice;
            cx.notify();
        });
        let chosen = noctura.prefs.quality == choice;
        row = row.child(chip(("settings-quality", choice as usize), label, chosen).on_press(pick));
    }
    let note = tr("Automată înseamnă acum {}: după ecranul tău și spațiul liber de pe disc. Un film 4K are 15–25 GB, unul 1080p 2–5 GB. În fereastra unui film poți alege oricând altă calitate.")
        .replace("{}", &step_name(noctura.preferred_quality_auto()));
    div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(heading("Ce caută „Redă”"))
        .child(goal_cards(noctura, "settings-goal", cx))
        .child(heading("Calitatea imaginii"))
        .child(row)
        .child(div().text_size(px(13.)).text_color(rgb(NOTE)).child(note))
}
