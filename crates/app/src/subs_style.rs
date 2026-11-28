//! Cum arată subtitrările: mărimea, culoarea, fundalul și cât de sus stau. Se
//! aleg în Setări, fila „Subtitrări” (`settings_subtitles.rs`), și se țin
//! în `prefs.json`, ca alegerea să rămână la filmul următor.
//!
//! Fiecare parte e un număr: indexul variantei alese din lista ei. Așa un rând
//! de butoane din meniu știe singur ce e ales, iar un număr ciudat din fișier
//! (scris de mână) cade pe varianta obișnuită, nu strică nimic.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SubStyle {
    pub size: usize,
    pub color: usize,
    pub back: usize,
    pub place: usize,
}

/// Mărime normală, albe, cu contur, jos: cum le arată mpv de la sine.
impl Default for SubStyle {
    fn default() -> Self {
        SubStyle {
            size: 1,
            color: 0,
            back: 0,
            place: 0,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Part {
    Size,
    Color,
    Back,
    Place,
}

/// Numele variantelor, în română; meniul le traduce cu `tr()`.
pub fn choices(part: Part) -> &'static [&'static str] {
    match part {
        Part::Size => &["Mică", "Normală", "Mare", "Foarte mare"],
        Part::Color => &["Albă", "Galbenă"],
        Part::Back => &["Contur", "Casetă"],
        Part::Place => &["Jos", "Mai sus"],
    }
}

impl SubStyle {
    pub fn get(&self, part: Part) -> usize {
        match part {
            Part::Size => self.size,
            Part::Color => self.color,
            Part::Back => self.back,
            Part::Place => self.place,
        }
    }

    pub fn set(&mut self, part: Part, choice: usize) {
        match part {
            Part::Size => self.size = choice,
            Part::Color => self.color = choice,
            Part::Back => self.back = choice,
            Part::Place => self.place = choice,
        }
    }
}
