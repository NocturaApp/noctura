//! Ce face o tastă apăsată într-un câmp de text: adaugă litera, șterge ultima
//! (Backspace) sau lipește textul din clipboard (Cmd+V). Separat de
//! `text_input.rs`, care desenează câmpul.

use gpui::{App, KeyDownEvent};

use crate::text_input::TextField;

/// Aplică tasta pe text. Întoarce `true` dacă textul s-a schimbat.
pub fn type_key(field: &mut TextField, event: &KeyDownEvent, cx: &mut App) -> bool {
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
