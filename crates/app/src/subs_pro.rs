//! „Modul Pro” al subtitrărilor, ca în VLC: fontul, mărimea exactă, culorile cu
//! transparență, conturul, umbra, caseta și înălțimea, fiecare reglabil. Când e
//! pornit, înlocuiește alegerile simple din `subs_style.rs`. Se ține în
//! `prefs.json`; mpv primește valorile în `player_mpv_subs_pro.rs`.

use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SubPro {
    pub on: bool,
    /// Numele familiei de fonturi; gol înseamnă fontul obișnuit al mpv.
    pub font: String,
    pub bold: bool,
    pub italic: bool,
    /// Culorile sunt RGB (0xRRGGBB); transparența e separată, în procente.
    pub text: u32,
    pub text_opacity: f32,
    pub outline: u32,
    pub outline_size: f32,
    pub shadow: u32,
    pub shadow_size: f32,
    pub boxed: bool,
    pub back: u32,
    pub back_opacity: f32,
    /// Mărimea, în procente din cea obișnuită.
    pub size: f32,
    /// Cât de sus stă textul, în procente din înălțimea imaginii (0 = jos de tot).
    pub lift: f32,
}

/// Cum arată mpv de la sine: alb, contur negru subțire, fără umbră, jos.
impl Default for SubPro {
    fn default() -> Self {
        SubPro {
            on: false,
            font: String::new(),
            bold: false,
            italic: false,
            text: 0xFFFFFF,
            text_opacity: 100.,
            outline: 0x000000,
            outline_size: 2.,
            shadow: 0x000000,
            shadow_size: 0.,
            boxed: false,
            back: 0x000000,
            back_opacity: 75.,
            size: 100.,
            lift: 0.,
        }
    }
}

/// Culoarea în forma cerută de mpv, „#AARRGGBB”, cu transparența dată în procente.
pub fn mpv_color(rgb: u32, opacity: f32) -> String {
    let alpha = (opacity.clamp(0., 100.) / 100. * 255.).round() as u32;
    format!("#{alpha:02X}{:06X}", rgb & 0xFFFFFF)
}

/// „#1A2B3C” sau „1a2b3c” → 0x1A2B3C; orice altceva e `None`.
pub fn parse_hex(text: &str) -> Option<u32> {
    let digits = text.trim().trim_start_matches('#');
    // „+12345” ar trece de from_str_radix; cerem șase cifre hexa curate.
    if digits.len() != 6 || !digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(digits, 16).ok()
}
