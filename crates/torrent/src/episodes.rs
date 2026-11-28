//! Episodul dintr-un nume de fișier: „S01E04”, „1x04”, „Chapter 4”, „Cap. 4”,
//! „Ep 04”, „E04”. Un pachet de sezon e un singur torrent cu multe fișiere; așa
//! găsim fișierul unui episod fără să descărcăm restul (PLAN.md, secțiunea 9b).
//! Aplicația folosește același cititor (și titlul de după număr) pentru capitolele
//! de pe archive.org.

use std::sync::LazyLock;

use regex::Regex;

/// Numărul găsit în nume. `season` lipsește la „Chapter 4” sau „Ep 04”.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Numbered {
    pub season: Option<u32>,
    pub episode: u32,
}

// Marginile `[^a-z0-9]` opresc potriviri din mijlocul cuvintelor sau al numerelor
// („1920x1080” nu e sezonul 20, „Recap 3” nu e capitolul 3).
static SEASON_EPISODE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:^|[^a-z0-9])s(\d{1,2})[ ._-]?e(\d{1,3})(?:[^0-9]|$)").unwrap()
});
static CROSS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(?:^|[^a-z0-9])(\d{1,2})x(\d{1,3})(?:[^0-9]|$)").unwrap());
// Cuvintele lungi stau înaintea celor scurte, altfel „ch” ar câștiga peste „chapter”.
static WORD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(?:^|[^a-z])(?:chapter|chap|capitolul|capitol|cap|ch|episodul|episode|ep|e|partea|part)[ ._#-]*(\d{1,3})(?:[^0-9]|$)",
    )
    .unwrap()
});

/// Episodul din numele fișierului; folderele din fața lui nu contează.
pub fn episode_in_name(path: &str) -> Option<Numbered> {
    let (found, _) = find(path)?;
    Some(found)
}

/// Titlul episodului din nume, după număr: „E04 - Battling the Sea Beast.mp4” dă
/// „Battling the Sea Beast”. `None` dacă după număr nu mai e nimic. E gândit pentru
/// capitolele de pe archive.org; la torrentele cu „1080p.WEB” după număr nu ajută.
pub fn episode_title(path: &str) -> Option<String> {
    let (_, rest) = find(path)?;
    let stem = match rest.rsplit_once('.') {
        Some((stem, _)) => stem,
        None => rest,
    };
    let title = stem.trim_matches(|c: char| c == ' ' || c == '-' || c == '_' || c == '.');
    match title.is_empty() {
        true => None,
        false => Some(title.replace(['_', '.'], " ")),
    }
}

/// Numărul și ce urmează după el în nume.
fn find(path: &str) -> Option<(Numbered, &str)> {
    let name = match path.rsplit_once('/') {
        Some((_, name)) => name,
        None => path,
    };
    for pattern in [&SEASON_EPISODE, &CROSS] {
        if let Some(found) = pattern.captures(name) {
            let numbered = Numbered {
                season: found[1].parse().ok(),
                episode: found[2].parse().ok()?,
            };
            return Some((numbered, &name[found.get(2)?.end()..]));
        }
    }
    let found = WORD.captures(name)?;
    let numbered = Numbered {
        season: None,
        episode: found[1].parse().ok()?,
    };
    Some((numbered, &name[found.get(1)?.end()..]))
}
