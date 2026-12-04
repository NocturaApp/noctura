//! Ce caută „Redă”: o variantă care pornește repede și curge fără opriri (cum a
//! fost mereu) sau cea mai bună imagine pentru ecranul omului (4K, Blu-ray, HDR),
//! cu fișiere mult mai mari. Se alege la prima pornire (`setup_quality.rs`) și
//! se schimbă din Setări → Redare; scorul variantelor e în `pick_score.rs`.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Goal {
    /// Fișiere ușoare, copii WEB: pornesc în câteva secunde.
    #[default]
    Streaming,
    /// Rezoluția cea mai mare pe care o arată ecranul, Blu-ray și HDR.
    Picture,
}

/// Titlul, eticheta, avantajele și dezavantajele fiecărei alegeri, în română
/// (se traduc unde se desenează, `goal_cards.rs`).
pub struct GoalText {
    pub goal: Goal,
    pub label: &'static str,
    pub tag: &'static str,
    pub pros: [&'static str; 2],
    pub cons: [&'static str; 2],
}

pub const GOALS: [GoalText; 2] = [
    GoalText {
        goal: Goal::Streaming,
        label: "Cea mai bună pentru streaming",
        tag: "Recomandat",
        pros: [
            "Filmul pornește în câteva secunde și nu se oprește să se încarce.",
            "Fișiere mici (2–8 GB), merge și pe o conexiune obișnuită.",
        ],
        cons: [
            "Imaginea e foarte bună, dar nu cea mai bună posibilă.",
            "Rar 4K, chiar dacă ecranul tău îl poate arăta.",
        ],
    },
    GoalText {
        goal: Goal::Picture,
        label: "Cea mai bună imagine",
        tag: "",
        pros: [
            "Cea mai bună copie pentru ecranul tău: 4K, Blu-ray, HDR.",
            "Detalii, culori și sunet ca pe disc.",
        ],
        cons: [
            "Fișiere mari (15–60 GB): pornesc mai greu și cer mult loc pe disc.",
            "Cere o conexiune rapidă; altfel filmul se poate opri să se încarce.",
        ],
    },
];
