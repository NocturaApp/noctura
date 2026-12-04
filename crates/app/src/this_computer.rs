//! Câteva texte au fost scrise întâi pentru Mac („Liber pe Mac”, „Biblioteca de
//! pe acest Mac”) și așa au intrat în toate cele 13 traduceri. Pe Windows și
//! Linux schimbăm doar cuvântul „Mac” în „PC”, după traducere, în loc să ținem
//! câte trei variante din fiecare text în fiecare limbă.

/// Textul tradus, cu „PC” în loc de „Mac” când aplicația nu rulează pe un Mac.
pub fn on_this_computer(text: &str) -> String {
    computer_word(text, cfg!(target_os = "macos"))
}

fn computer_word(text: &str, on_mac: bool) -> String {
    match on_mac {
        true => text.to_string(),
        false => text.replace("Mac", "PC"),
    }
}

#[cfg(test)]
mod tests {
    use super::computer_word;

    #[test]
    fn windows_and_linux_say_pc() {
        assert_eq!(
            computer_word("Liber pe Mac: 4 GB", false),
            "Liber pe PC: 4 GB"
        );
        assert_eq!(
            computer_word("The library on this Mac", false),
            "The library on this PC"
        );
        assert_eq!(
            computer_word("Liber pe Mac: 4 GB", true),
            "Liber pe Mac: 4 GB"
        );
    }
}
