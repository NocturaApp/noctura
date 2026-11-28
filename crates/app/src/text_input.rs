//! Un câmp de text simplu: litere, spațiu, Backspace și Cmd+V. GPUI nu are un
//! câmp gata făcut, iar unul complet (selecție, cursor mutat cu săgețile) ar
//! fi mult cod; pentru căutare și setări ajunge să scrii și să ștergi la capăt.

use gpui::{
    App, ClickEvent, Context, Div, FocusHandle, InteractiveElement, KeyDownEvent, ParentElement,
    Stateful, Styled, Window, div, px, rgb,
};

use crate::focus_press::OnPress;
use crate::noctura::Noctura;
use crate::text_input_content::content;
use crate::text_input_keys::type_key;
use crate::theme::ACCENT;

pub struct TextField {
    pub text: String,
    pub focus: FocusHandle,
    /// Câmp de parolă: pe ecran apar doar buline.
    pub secret: bool,
}

impl TextField {
    pub fn new(cx: &mut App, text: &str) -> Self {
        TextField {
            text: text.to_string(),
            focus: cx.focus_handle(),
            secret: false,
        }
    }

    /// Un câmp gol de parolă.
    pub fn secret(cx: &mut App) -> Self {
        TextField {
            secret: true,
            ..TextField::new(cx, "")
        }
    }
}

/// Câmpul desenat. `pick` spune unde stă câmpul în `Noctura`, ca tastele apăsate
/// să ajungă în el; e o funcție simplă, de exemplu `|s| &mut s.search.query`.
pub fn text_field(
    id: &'static str,
    field: &TextField,
    placeholder: &'static str,
    pick: fn(&mut Noctura) -> &mut TextField,
    window: &Window,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let focused = field.focus.is_focused(window);
    // Cât câmpul are focusul, săgețile și Backspace sunt ale lui, nu ale navigării.
    if focused {
        crate::focus_nav::note_typing();
    }
    let on_key = cx.listener(move |noctura, event: &KeyDownEvent, window, cx| {
        // Escape lasă câmpul, ca săgețile să mute iar focusul între butoane.
        if event.keystroke.key == "escape" {
            window.blur();
            cx.notify();
            return;
        }
        if type_key(pick(noctura), event, cx) {
            noctura.text_changed(id, cx);
            cx.notify();
        }
    });
    let on_click = cx.listener(move |noctura, _: &ClickEvent, window, cx| {
        window.focus(&pick(noctura).focus);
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
