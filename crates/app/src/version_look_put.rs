//! Pune un cuvânt în bucata lui din `Look` (`version_look.rs`). Steagurile și
//! barele dintre ele („🇬🇧 / 🇮🇹”) se adună separat, oriunde ar apărea.

use crate::version_look::{Field, Look};

pub fn put(look: &mut Look, field: Field, word: &str) {
    if word == "/" {
        return;
    }
    if is_flag(word) {
        look.flags.push(word.to_string());
        return;
    }
    let target = match field {
        Field::File => &mut look.file,
        Field::Seeders => &mut look.seeders,
        Field::Size => &mut look.size,
        Field::Provider => &mut look.provider,
        Field::Extra => &mut look.extra,
    };
    if !target.is_empty() {
        target.push(' ');
    }
    target.push_str(word);
}

/// Un steag e făcut doar din „litere regionale” (U+1F1E6…U+1F1FF).
fn is_flag(word: &str) -> bool {
    !word.is_empty()
        && word
            .chars()
            .all(|c| ('\u{1F1E6}'..='\u{1F1FF}').contains(&c))
}
