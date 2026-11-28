//! Sursele dublate într-o limbă străină (PLAN.md, secțiunea 4c): „Redă” nu trebuie
//! să pornească un film doar cu sunet în rusă pentru cineva care vorbește română.
//! Le recunoaștem după steagurile puse de sursă (Torrentio: „🇷🇺”) sau după un
//! titlu scris cu litere chirilice, când nimic nu arată engleza sau limba omului.

use crate::lang::Lang;
use crate::lang_audio::flags;
use crate::pick_text::words;

/// Cuvinte care arată că fișierul are și sunetul în engleză.
const ENGLISH_WORDS: [&str; 5] = ["eng", "english", "multi", "dual", "original"];

/// Sursa are sunet doar într-o limbă pe care omul n-a ales-o și care nu e engleza.
pub fn foreign_only(labels: &[String], lang: Lang) -> bool {
    let mut foreign = false;
    for label in labels {
        if understood(label, lang) {
            return false;
        }
        // Pentru cine a ales rusa, literele chirilice nu înseamnă o limbă străină.
        let cyrillic = is_cyrillic(label) && lang != Lang::Ru;
        foreign = foreign || has_flag(label) || cyrillic;
    }
    foreign
}

/// Textul arată engleza sau limba omului.
fn understood(label: &str, lang: Lang) -> bool {
    for flag in flags(Lang::En).iter().chain(flags(lang)) {
        if label.contains(flag) {
            return true;
        }
    }
    words(label)
        .iter()
        .any(|word| ENGLISH_WORDS.contains(&word.as_str()))
}

/// Un steag de țară: două litere „regionale” Unicode una după alta.
fn has_flag(label: &str) -> bool {
    label
        .chars()
        .any(|c| ('\u{1F1E6}'..='\u{1F1FF}').contains(&c))
}

fn is_cyrillic(label: &str) -> bool {
    label
        .chars()
        .any(|c| ('\u{0400}'..='\u{04FF}').contains(&c))
}
