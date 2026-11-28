//! Pastilele de calitate de deasupra listei de variante: „Toate · 58”, „4K · 20”,
//! „1080p · 25”… Lista se deschide pe calitatea preferată (dacă are variante în
//! ea), ca omul care vrea 1080p să nu caute printre zeci de fișiere 4K. Pastilele
//! arată și câte variante sunt, deci se vede că lista continuă mai jos.

use gpui::{ClickEvent, Context, Div, ParentElement, Stateful, Styled, div, px};

use crate::chip::chip;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::pick_text::quality;
use crate::quality::{STEPS, step, step_name};
use crate::versions::{Version, Versions};

/// Pastila „Toate”.
pub const ALL: u32 = u32::MAX;

pub fn version_step(version: &Version) -> u32 {
    step(quality(&version.label))
}

/// Treapta arătată acum în listă.
pub fn shown_step(versions: &Versions) -> u32 {
    if let Some(chosen) = versions.filter {
        return chosen;
    }
    let preferred = step(Some(versions.preferred));
    match versions.list.iter().any(|v| version_step(v) == preferred) {
        true => preferred,
        false => ALL,
    }
}

pub fn quality_chips(versions: &Versions, cx: &mut Context<Noctura>) -> Div {
    let shown = shown_step(versions);
    let all = format!("{} · {}", tr("Toate"), versions.list.len());
    let mut row = div()
        .flex()
        .flex_wrap()
        .gap(px(8.))
        .child(one(ALL, all, shown, cx));
    for wanted in STEPS.into_iter().chain([0]) {
        let count = versions
            .list
            .iter()
            .filter(|v| version_step(v) == wanted)
            .count();
        if count > 0 {
            let label = format!("{} · {count}", step_name(wanted));
            row = row.child(one(wanted, label, shown, cx));
        }
    }
    row
}

fn one(wanted: u32, label: String, shown: u32, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let pick = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
        if let Some(state) = &mut noctura.details {
            state.versions.filter = Some(wanted);
            state.versions.extra = 0;
        }
        cx.notify();
    });
    chip(("details-quality", wanted as usize), label, wanted == shown)
        .h(px(32.))
        .on_press(pick)
}
