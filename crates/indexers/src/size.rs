//! Mărimi și numere scrise de oameni: „1.4 GB”, „700 MiB”, „252757326”, „1,234”.
//! API-urile dau de obicei octeți, paginile HTML dau text; ambele ajung aici.

/// Octeții dintr-o mărime. Fără unitate, numărul e deja în octeți.
pub fn parse_size(text: &str) -> Option<u64> {
    let text = text.trim();
    let split = text
        .find(|letter: char| letter.is_alphabetic())
        .unwrap_or(text.len());
    let (number, unit) = text.split_at(split);
    let unit = unit.trim().to_lowercase();
    if unit.is_empty() {
        return digits(number);
    }
    let multiplier: f64 = match unit.as_str() {
        "b" | "bytes" => 1.0,
        "kb" => 1e3,
        "mb" => 1e6,
        "gb" => 1e9,
        "tb" => 1e12,
        "kib" => 1024.0,
        "mib" => 1024.0 * 1024.0,
        "gib" => 1024.0 * 1024.0 * 1024.0,
        "tib" => 1024.0 * 1024.0 * 1024.0 * 1024.0,
        _ => return None,
    };
    // Cu unitate, virgula e zecimală („1,4 GB” scris în română).
    let value: f64 = number.trim().replace(',', ".").parse().ok()?;
    Some((value * multiplier) as u64)
}

/// Un număr întreg, cu sau fără separatoare de mii („1,234”, „1.234”, „1 234”).
pub fn parse_count(text: &str) -> Option<u32> {
    let digits = digits(text)?;
    u32::try_from(digits).ok()
}

/// Doar cifrele din text, ca număr; `None` dacă nu e nicio cifră sau apare altceva.
fn digits(text: &str) -> Option<u64> {
    let mut kept = String::new();
    for letter in text.trim().chars() {
        match letter {
            '0'..='9' => kept.push(letter),
            ',' | '.' | ' ' | '\u{a0}' => {}
            _ => return None,
        }
    }
    kept.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_sizes() {
        assert_eq!(parse_size("252757326"), Some(252_757_326));
        assert_eq!(parse_size("1,320,241,965"), Some(1_320_241_965));
        assert_eq!(parse_size("1.5 GB"), Some(1_500_000_000));
        assert_eq!(parse_size("1,5 GiB"), Some(1_610_612_736));
        assert_eq!(parse_size("700MiB"), Some(734_003_200));
        assert_eq!(parse_size("mare"), None);
        assert_eq!(parse_size("3 parsecs"), None);
    }

    #[test]
    fn reads_counts() {
        assert_eq!(parse_count(" 1,234 "), Some(1234));
        assert_eq!(parse_count("12"), Some(12));
        assert_eq!(parse_count("n/a"), None);
    }
}
