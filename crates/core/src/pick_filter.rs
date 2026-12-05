//! Ce nu intră deloc în alegerea automată (PLAN.md, secțiunea 4c, pasul 2):
//! filmări din sală (cam, telesync), fișiere care nu sunt video (`.exe`, arhive)
//! și mărimi care nu se potrivesc cu durata filmului. Un om le poate alege totuși
//! din listă; doar „Redă” le ocolește.

use crate::pick_text::words;

/// Cuvinte care înseamnă o filmare din sală sau o copie de proastă calitate.
const CAM_WORDS: [&str; 10] = [
    "cam", "camrip", "hdcam", "ts", "hdts", "telesync", "tc", "hdtc", "telecine", "pdvd",
];

/// Terminații de fișiere care nu se redau: programe și arhive (deseori cu parolă).
const BAD_ENDINGS: [&str; 9] = [
    ".exe", ".msi", ".bat", ".scr", ".lnk", ".zip", ".rar", ".7z", ".tar",
];

/// Cât de puțin sau cât de mult poate avea un minut de film, ca mărimea să fie
/// credibilă: sub 1 MiB pe minut e un fals, peste 1 GiB pe minut nu există.
const MIN_PER_MINUTE: u64 = 1024 * 1024;
const MAX_PER_MINUTE: u64 = 1024 * 1024 * 1024;

pub fn is_cam(text: &str) -> bool {
    // „film.ts” e doar un fișier MPEG-TS, nu un telesync: terminația nu contează.
    let mut cleaned = String::new();
    for part in text.split_whitespace() {
        let lower = part.to_lowercase();
        let part = match lower.strip_suffix(".ts") {
            Some(name) => name.to_string(),
            None => lower,
        };
        cleaned.push_str(&part);
        cleaned.push(' ');
    }
    for word in words(&cleaned) {
        if CAM_WORDS.contains(&word.as_str()) {
            return true;
        }
    }
    false
}

/// Un nume de fișier sau un link care se termină ca un program sau o arhivă.
pub fn is_bad_file(text: &str) -> bool {
    for part in text.split_whitespace() {
        let lower = part.to_lowercase();
        for ending in BAD_ENDINGS {
            if lower.ends_with(ending) {
                return true;
            }
        }
    }
    false
}

/// Mărimea nu se potrivește cu durata. Fără una dintre ele nu putem spune nimic.
pub fn absurd_size(size: Option<u64>, minutes: Option<u32>) -> bool {
    let (Some(size), Some(minutes)) = (size, minutes) else {
        return false;
    };
    if minutes == 0 {
        return false;
    }
    let per_minute = size / u64::from(minutes);
    !(MIN_PER_MINUTE..=MAX_PER_MINUTE).contains(&per_minute)
}
