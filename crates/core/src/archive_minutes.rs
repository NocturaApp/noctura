//! Durata din metadatele Internet Archive, în minute: din câmpul `runtime` al
//! titlului sau din lungimea unui fișier. Separat de `archive_text.rs`, pentru că
//! oamenii scriu durata în multe feluri și citirea ei e o idee de sine stătătoare.

/// Durata din câmpul `runtime`: „14:48”, „1:33:20” sau „93 min”. Un număr
/// singur e în minute, cum îl scriu oamenii care încarcă filme pe archive.org.
pub fn minutes(runtime: &str) -> Option<u32> {
    if runtime.contains(':') {
        return clock_minutes(runtime);
    }
    let mut digits = String::new();
    for letter in runtime.trim().chars() {
        match letter.is_ascii_digit() || letter == '.' {
            true => digits.push(letter),
            false => break,
        }
    }
    round_minutes(digits.parse::<f64>().ok()? * 60.)
}

/// Durata unui fișier din lista `files`: secunde („888.06”) sau ceas („14:48”).
pub fn file_minutes(length: &str) -> Option<u32> {
    if length.contains(':') {
        return clock_minutes(length);
    }
    round_minutes(length.trim().parse::<f64>().ok()?)
}

fn clock_minutes(clock: &str) -> Option<u32> {
    let mut seconds = 0.;
    for part in clock.trim().split(':') {
        seconds = seconds * 60. + part.trim().parse::<f64>().ok()?;
    }
    round_minutes(seconds)
}

/// Rotunjit la cel mai apropiat minut, dar cel puțin 1, ca un scurtmetraj să nu
/// apară cu „0 min”.
fn round_minutes(seconds: f64) -> Option<u32> {
    match seconds > 0. {
        true => Some(((seconds / 60.).round() as u32).max(1)),
        false => None,
    }
}
