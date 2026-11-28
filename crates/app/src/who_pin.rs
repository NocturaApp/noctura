//! Cererea de PIN, când cineva vrea să iasă dintr-un profil „Copii” cu PIN:
//! spre alt profil sau spre gestionarea profilurilor. Fără PIN-ul bun rămâne
//! în profilul copiilor; „Înapoi” îl duce la dalele profilurilor.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Styled, Window, div,
    px, rgb,
};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::setup_buttons::{ghost_button, primary_button};
use crate::text_input::text_field;
use crate::theme::{ACCENT, SURFACE, TEXT_MUTED};

pub fn pin_prompt(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let field = text_field(
        "viewer-pin-check",
        &noctura.viewers.pin,
        tr("PIN"),
        |s| &mut s.viewers.pin,
        window,
        cx,
    );
    let go = primary_button("Continuă")
        .id("viewer-pin-go")
        .on_press(cx.listener(|noctura, _: &ClickEvent, window, cx| noctura.check_pin(window, cx)));
    let back = ghost_button("Înapoi")
        .id("viewer-pin-back")
        .on_press(cx.listener(|noctura, _: &ClickEvent, _, cx| {
            noctura.viewers.leaving = None;
            noctura.viewers.wrong_pin = false;
            cx.notify();
        }));
    let mut el = div()
        .w(px(400.))
        .flex()
        .flex_col()
        .gap(px(18.))
        .child(
            div()
                .text_size(px(32.))
                .font_weight(FontWeight::BOLD)
                .child(tr("Introdu PIN-ul")),
        )
        .child(
            div()
                .text_size(px(15.))
                .text_color(rgb(TEXT_MUTED))
                .child(tr("Ieșirea din profilul „Copii” e protejată cu PIN.")),
        )
        .child(field.bg(rgb(SURFACE)));
    if noctura.viewers.wrong_pin {
        el = el.child(
            div()
                .text_color(rgb(ACCENT))
                .child(tr("PIN greșit. Mai încearcă.")),
        );
    }
    el.child(div().flex().gap(px(12.)).child(go).child(back))
}
