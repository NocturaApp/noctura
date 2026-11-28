//! Avatarele care vin cu aplicația, ca la Netflix: omul alege unul pentru profil,
//! nu încarcă o poză. Sunt de la DiceBear („Adventurer Neutral” și „Fun Emoji”),
//! cu licență CC BY 4.0; autorii sunt în `assets/avatars/LICENSE.md`.
//! Profilul ține doar numele avatarului; unul necunoscut (scos dintr-o versiune
//! nouă sau scris de mână) lasă avatarul cu culoarea și prima literă.

/// Numele fișierelor din `assets/avatars`, fără „.svg”, în ordinea din formular.
pub const AVATARS: [&str; 24] = [
    "adventurer-01",
    "adventurer-02",
    "adventurer-03",
    "adventurer-04",
    "adventurer-05",
    "adventurer-06",
    "adventurer-07",
    "adventurer-08",
    "adventurer-09",
    "adventurer-10",
    "adventurer-11",
    "adventurer-12",
    "emoji-01",
    "emoji-02",
    "emoji-03",
    "emoji-04",
    "emoji-05",
    "emoji-06",
    "emoji-07",
    "emoji-08",
    "emoji-09",
    "emoji-10",
    "emoji-11",
    "emoji-12",
];

/// Avatarul cu numele dat, dacă vine cu aplicația.
pub fn known(name: &str) -> bool {
    AVATARS.contains(&name)
}

/// Calea pentru `img()`, din `assets`.
pub fn avatar_asset(name: &str) -> String {
    format!("avatars/{name}.svg")
}
