//! Textele din metadatele Internet Archive aduse la forma în care le arătăm:
//! descrierea fără HTML și licența cu un nume scurt (durata e în `archive_minutes.rs`).

use crate::title_meta::License;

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
