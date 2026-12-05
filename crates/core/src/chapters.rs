//! Capitolele din fișierul filmului, pentru „Sari peste intro” ca pe Netflix.
//! Multe episoade (mai ales de la grupurile de release) au capitole numite
//! „Intro”, „Opening” sau „Recap”; când poziția e într-unul din ele, playerul
//! arată butonul, iar el sare la începutul capitolului următor. Fără capitole
//! cu astfel de nume nu arătăm nimic: nu ghicim unde se termină genericul.
//! Tot de aici aflăm când a început genericul de final („Credits”, „Ending”),
//! ca „Urmează” să apară de atunci, nu abia la ultima secundă.

use serde::Deserialize;

/// Un capitol, cum îl dă mpv în `chapter-list` (JSON).
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Chapter {
    #[serde(default)]
    pub title: String,
    /// Secunda la care începe.
    pub time: f64,
}

/// Ce se poate sări.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Skippable {
    Intro,
    Recap,
}

pub fn parse(json: &str) -> Vec<Chapter> {
    serde_json::from_str(json).unwrap_or_default()
}

/// Dacă `position` e într-un intro sau rezumat: ce fel și unde se termină.
pub fn skippable_at(chapters: &[Chapter], position: f64) -> Option<(Skippable, f64)> {
    let mut current = None;
    for (index, chapter) in chapters.iter().enumerate() {
        if chapter.time <= position {
            current = Some(index);
        }
    }
    let index = current?;
    let kind = kind_of(&chapters[index].title)?;
    // Ultimul capitol n-are sfârșit cunoscut: nu sărim până la finalul filmului.
    let end = chapters.get(index + 1)?.time;
    Some((kind, end))
}

/// Dacă `position` e în genericul de final. Primul capitol nu se pune: acolo
/// „Credits” e genericul de început.
pub fn in_credits(chapters: &[Chapter], position: f64) -> bool {
    let mut current = None;
    for (index, chapter) in chapters.iter().enumerate() {
        if chapter.time <= position {
            current = Some(index);
        }
    }
    match current {
        Some(index) if index > 0 => is_ending(&chapters[index].title),
        _ => false,
    }
}

/// „End Credits”, „Ending”, „ED” (la anime), „Preview” (o scenă din episodul
/// următor). „Opening Credits” e intro, deci nu e și final.
fn is_ending(title: &str) -> bool {
    if kind_of(title).is_some() {
        return false;
    }
    let title = title.to_lowercase();
    for word in title.split(|c: char| !c.is_alphanumeric()) {
        if let "credits" | "ending" | "outro" | "ed" | "preview" = word {
            return true;
        }
    }
    false
}

/// După cuvintele din titlu, ca „Opening Credits” să conteze, dar „Development” nu.
fn kind_of(title: &str) -> Option<Skippable> {
    let title = title.to_lowercase();
    for word in title.split(|c: char| !c.is_alphanumeric()) {
        match word {
            "intro" | "opening" | "op" => return Some(Skippable::Intro),
            "recap" | "previously" => return Some(Skippable::Recap),
            _ => {}
        }
    }
    None
}
