//! Textele din metadatele Internet Archive aduse la forma în care le arătăm:
//! descrierea fără HTML, durata în minute și licența cu un nume scurt.

use crate::archive_meta::License;

/// Descrierea vine adesea ca HTML (`<p>`, `<br>`, `&amp;`). Scoatem etichetele,
/// înlocuim entitățile obișnuite și strângem spațiile, ca textul să curgă normal.
pub fn strip_html(html: &str) -> String {
    let mut plain = String::new();
    let mut in_tag = false;
    for letter in html.chars() {
        match (in_tag, letter) {
            (false, '<') => in_tag = true,
            // O etichetă desparte cuvinte („a<br>b”), deci lasă un spațiu în locul ei.
            (true, '>') => {
                in_tag = false;
                plain.push(' ');
            }
            (false, other) => plain.push(other),
            (true, _) => {}
        }
    }
    let decoded = decode_entities(&plain);
    let mut words = Vec::new();
    for word in decoded.split_whitespace() {
        words.push(word);
    }
    words.join(" ")
}

fn decode_entities(text: &str) -> String {
    let pairs = [
        ("&nbsp;", " "),
        ("&quot;", "\""),
        ("&#39;", "'"),
        ("&apos;", "'"),
        ("&lt;", "<"),
        ("&gt;", ">"),
        // Ultimul, ca „&amp;lt;” să rămână „&lt;”, cum l-a scris autorul.
        ("&amp;", "&"),
    ];
    let mut out = text.to_string();
    for (entity, letter) in pairs {
        out = out.replace(entity, letter);
    }
    out
}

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

/// Numele scurt al licenței din adresa ei: „…/licenses/by-nc-sa/4.0/” dă
/// „CC BY-NC-SA 4.0”. O adresă necunoscută rămâne cum e, ca să se poată verifica.
pub fn license(url: &str) -> License {
    if url.contains("publicdomain/zero") {
        return License::Named("CC0".to_string());
    }
    if url.contains("publicdomain") {
        return License::PublicDomain;
    }
    let Some((_, rest)) = url.split_once("creativecommons.org/licenses/") else {
        return License::Named(url.trim().to_string());
    };
    let mut parts = vec!["CC".to_string()];
    for part in rest.split('/') {
        if !part.is_empty() {
            parts.push(part.to_uppercase());
        }
    }
    License::Named(parts.join(" "))
}

/// Primele cuvinte dintr-un text lung, cât încap în `max` litere, cu „…” la final.
pub fn short(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let mut out = String::new();
    for word in text.split_whitespace() {
        if out.chars().count() + word.chars().count() + 1 > max {
            break;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
    }
    out.push('…');
    out
}
