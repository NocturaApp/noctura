//! Ce se vede înăuntrul câmpului de text: textul scris sau cel de ajutor și
//! cursorul care clipește cât câmpul are focusul. Separat de `text_input.rs`,
//! care ascultă tastele și click-urile.

use gpui::{Div, ParentElement, Styled, div, px, rgb};

use crate::anim::blink;
use crate::text_input::TextField;
use crate::theme::{ACCENT, TEXT, TEXT_MUTED};

pub fn content(
    id: &'static str,
    field: &TextField,
    placeholder: &'static str,
    focused: bool,
) -> Div {
    let text = match field.text.is_empty() {
        true => div().text_color(rgb(TEXT_MUTED)).child(placeholder),
        false => div().text_color(rgb(TEXT)).child(shown(field)),
    };
    let row = div().flex().items_center().min_w(px(0.)).overflow_hidden();
    // Cursorul clipitor apare doar cât câmpul are focusul; când e gol stă înaintea textului de ajutor.
    match (focused, field.text.is_empty()) {
        (false, _) => row.child(text),
        (true, true) => row.child(caret(id)).child(text),
        (true, false) => row.child(text).child(caret(id)),
    }
}

/// Parola nu se vede: câte o bulină pentru fiecare literă.
fn shown(field: &TextField) -> String {
    match field.secret {
        true => "•".repeat(field.text.chars().count()),
        false => field.text.clone(),
    }
}

fn caret(id: &'static str) -> gpui::AnimationElement<Div> {
    blink(
        (id, 1usize),
        div().w(px(2.)).h(px(20.)).mx(px(1.)).bg(rgb(ACCENT)),
    )
}
