//! Ce caută „Redă”: o variantă care pornește repede și curge fără opriri sau
//! cea mai bună imagine pentru ecran (4K, Blu-ray, HDR), cu fișiere mult mai
//! mari. Scorul fiecărei alegeri e în `pick_picture.rs`; textele cu avantajele
//! și dezavantajele țin de fiecare aplicație.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Goal {
    /// Fișiere ușoare, copii WEB: pornesc în câteva secunde.
    #[default]
    Streaming,
    /// Rezoluția cea mai mare pe care o arată ecranul, Blu-ray și HDR.
    Picture,
}
