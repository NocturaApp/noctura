//! Ce face o tastă apăsată într-un câmp de text: adaugă litera, șterge ultima
//! (Backspace), ultimul cuvânt (⌥⌫) sau tot (⌘⌫), lipește (⌘V), copiază (⌘C) sau
//! taie (⌘X). Câmpul n-are selecție, așa că ⌘C și ⌘X iau tot textul: de obicei
//! e un link sau o căutare scurtă. Separat de `text_input.rs`, care desenează câmpul.

use gpui::{App, ClipboardItem, KeyDownEvent};

use crate::text_input::TextField;

/// Aplică tasta pe text. Întoarce `true` dacă textul s-a schimbat.
pub fn type_key(field: &mut TextField, event: &KeyDownEvent, cx: &mut App) -> bool {
    let key = &event.keystroke;
    if key.modifiers.platform || key.modifiers.control {
        return command_key(field, &key.key, cx);
    }
    match key.key.as_str() {
        "backspace" if key.modifiers.alt => drop_word(field),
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

fn command_key(field: &mut TextField, key: &str, cx: &mut App) -> bool {
    match key {
        "v" => {
            let Some(pasted) = cx.read_from_clipboard().and_then(|c| c.text()) else {
                return false;
            };
            // Un link lipit poate veni cu un rând nou la capăt; îl păstrăm pe un singur rând.
            field.text.push_str(pasted.trim());
            true
        }
        "c" => {
            cx.write_to_clipboard(ClipboardItem::new_string(field.text.clone()));
            false
        }
        "x" => {
            cx.write_to_clipboard(ClipboardItem::new_string(field.text.clone()));
            clear(field)
        }
        "backspace" => clear(field),
        _ => false,
    }
}

fn clear(field: &mut TextField) -> bool {
    let had = !field.text.is_empty();
    field.text.clear();
    had
}

/// Ca pe Mac: întâi spațiile de la capăt, apoi cuvântul dinaintea lor.
fn drop_word(field: &mut TextField) -> bool {
    let before = field.text.len();
    let kept = field.text.trim_end().len();
    field.text.truncate(kept);
    match field.text.rfind(' ') {
        Some(space) => field.text.truncate(space + 1),
        None => field.text.clear(),
    }
    field.text.len() != before
}
