//! Ordinea add-on-urilor comunității după popularitate. Lista de pe
//! stremio-addons.net (JSON) nu spune cât de folosit e un add-on; pagina lor
//! „Popular” (`/addons?sort=popular`) îl arată doar ca ordinea linkurilor
//! `/addons/<nume>`. Luăm ordinea de acolo și o potrivim cu numele din listă.
//! Dacă pagina își schimbă forma, nu găsim nimic și rămâne ordinea listei.

use noctura_addons::Listed;

/// Numele din linkurile `href="/addons/torrentio"`, o dată fiecare, în ordine.
pub fn slugs(html: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for piece in html.split("href=\"/addons/").skip(1) {
        let name = piece.split('"').next().unwrap_or_default();
        let plain = name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !name.is_empty() && plain && !found.iter().any(|known| known == name) {
            found.push(name.to_string());
        }
    }
    found
}

/// „MediaFusion | ElfHosted” devine „mediafusion-elfhosted”, ca pe site.
pub fn slug(name: &str) -> String {
    let mut out = String::new();
    for letter in name.to_lowercase().chars() {
        match letter.is_ascii_alphanumeric() {
            true => out.push(letter),
            false if !out.is_empty() && !out.ends_with('-') => out.push('-'),
            false => {}
        }
    }
    out.trim_end_matches('-').to_string()
}

/// Întâi cele populare, în ordinea de pe site; apoi restul, în ordinea listei.
pub fn by_popularity(list: Vec<Listed>, popular: &[String]) -> Vec<Listed> {
    let mut rest = list;
    let mut sorted = Vec::new();
    for wanted in popular {
        if let Some(index) = rest.iter().position(|l| slug(&l.manifest.name) == *wanted) {
            sorted.push(rest.remove(index));
        }
    }
    sorted.extend(rest);
    sorted
}
