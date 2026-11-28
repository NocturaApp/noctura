//! Un câmp de text simplu: litere, spațiu, Backspace și Cmd+V. GPUI nu are un
//! câmp gata făcut, iar unul complet (selecție, cursor mutat cu săgețile) ar
//! fi mult cod; pentru căutare și setări ajunge să scrii și să ștergi la capăt.

use gpui::{
    App, ClickEvent, Context, Div, FocusHandle, InteractiveElement, KeyDownEvent, ParentElement,
    Stateful, Styled, Window, div, px, rgb,
};

use crate::anim::blink;
use crate::focus_press::OnPress;
use crate::swell::Swell;
use crate::theme::{ACCENT, TEXT, TEXT_MUTED};

pub struct TextField {
    pub text: String,
    pub focus: FocusHandle,
}

impl TextField {
    pub fn new(cx: &mut App, text: &str) -> Self {
        TextField {
            text: text.to_string(),
            focus: cx.focus_handle(),
        }
    }
}

/// Câmpul desenat. `pick` spune unde stă câmpul în `Swell`, ca tastele apăsate
/// să ajungă în el; e o funcție simplă, de exemplu `|s| &mut s.search.query`.
pub fn text_field(
    id: &'static str,
    field: &TextField,
    placeholder: &'static str,
    pick: fn(&mut Swell) -> &mut TextField,
    window: &Window,
    cx: &mut Context<Swell>,
) -> Stateful<Div> {
    let focused = field.focus.is_focused(window);
    // Cât câmpul are focusul, săgețile și Backspace sunt ale lui, nu ale navigării.
    if focused {
        crate::focus_nav::note_typing();
    }
    let on_key = cx.listener(move |swell, event: &KeyDownEvent, window, cx| {
        // Escape lasă câmpul, ca săgețile să mute iar focusul între butoane.
        if event.keystroke.key == "escape" {
            window.blur();
            cx.notify();
            return;
        }
        if type_key(pick(swell), event, cx) {
            swell.text_changed(id, cx);
            cx.notify();
        }
    });
    let on_click = cx.listener(move |swell, _: &ClickEvent, window, cx| {
        window.focus(&pick(swell).focus);
        cx.notify();
    });

    let border = match focused {
        true => ACCENT,
        false => 0x2A3247,
    };
    let el = div()
        .id(id)
        .track_focus(&field.focus)
        .on_key_down(on_key)
        .h(px(44.))
        .px(px(14.))
        .flex()
        .items_center()
        .rounded(px(8.))
        .bg(rgb(0x1F2638))
        .border_1()
        .border_color(rgb(border))
        .text_size(px(15.))
        .cursor_text()
        .child(content(id, field, placeholder, focused));
    el.on_press(on_click)
}

fn content(id: &'static str, field: &TextField, placeholder: &'static str, focused: bool) -> Div {
    let text = match field.text.is_empty() {
        true => div().text_color(rgb(TEXT_MUTED)).child(placeholder),
        false => div().text_color(rgb(TEXT)).child(field.text.clone()),
    };
    let row = div().flex().items_center().min_w(px(0.)).overflow_hidden();
    // Cursorul clipitor apare doar cât câmpul are focusul; când e gol stă înaintea textului de ajutor.
    match (focused, field.text.is_empty()) {
        (false, _) => row.child(text),
        (true, true) => row.child(caret(id)).child(text),
        (true, false) => row.child(text).child(caret(id)),
    }
}

fn caret(id: &'static str) -> gpui::AnimationElement<Div> {
    blink(
        (id, 1usize),
        div().w(px(2.)).h(px(20.)).mx(px(1.)).bg(rgb(ACCENT)),
    )
}

/// Aplică tasta pe text. Întoarce `true` dacă textul s-a schimbat.
fn type_key(field: &mut TextField, event: &KeyDownEvent, cx: &mut App) -> bool {
    let key = &event.keystroke;
    if key.modifiers.platform || key.modifiers.control {
        if key.key != "v" {
            return false;
        }
        let Some(pasted) = cx.read_from_clipboard().and_then(|c| c.text()) else {
            return false;
        };
        // Un link lipit poate veni cu un rând nou la capăt; îl păstrăm pe un singur rând.
        field.text.push_str(pasted.trim());
        return true;
    }
    match key.key.as_str() {
        "backspace" => field.text.pop().is_some(),
        "enter" | "escape" | "tab" => false,
        _ => match &key.key_char {
            Some(typed) => {
                field.text.push_str(typed);
                true
            }
            None => false,
        },
    }
}
