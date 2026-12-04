//! Profilurile celor care se uită, ca la Netflix: numele, culoarea avatarului,
//! dacă e un profil „Copii”, PIN-ul și folderul cu datele lui (gusturi, istoric,
//! „Lista mea”, limba). `uid` e același pe toate dispozitivele legate de server. Le spunem „viewer”: `profile.rs` e deja profilul de gust al
//! recomandărilor, iar `Account` e contul serverului de acasă.

use serde::{Deserialize, Serialize};

/// Folderul în care stau profilurile adăugate, în folderul Noctura.
pub const PROFILES: &str = "profiles";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Viewer {
    /// Locul în lista de pe acest dispozitiv.
    pub id: u32,
    /// Același pe toate dispozitivele legate de server (`viewer_uid.rs`).
    pub uid: String,
    pub name: String,
    /// Locul culorii în `who_colors::COLORS`.
    pub color: usize,
    pub kids: bool,
    /// Gol înseamnă fără PIN. E o încuietoare de familie, ca la Netflix, nu o
    /// parolă de cont, deci stă ca text: un adult o poate citi oricum din fișier.
    pub pin: String,
    /// Relativ la folderul Noctura. Gol la profilul principal: datele de dinainte
    /// de profiluri au rămas unde erau, iar serverul de acasă le citește de acolo.
    pub folder: String,
    /// Avatarul ales dintre cele care vin cu aplicația (`avatars.rs`), ca „fox”.
    /// Gol înseamnă fără desen: avatarul arată culoarea și prima literă.
    pub picture: String,
}

impl Viewer {
    /// Profilul principal ține datele vechi, deci nu se poate șterge.
    pub fn is_main(&self) -> bool {
        self.folder.is_empty()
    }

    /// Prima literă a numelui, pe avatar.
    pub fn initial(&self) -> String {
        match self.name.trim().chars().next() {
            Some(letter) => letter.to_uppercase().collect(),
            None => "?".to_string(),
        }
    }

    /// Intrarea în profil cere PIN-ul.
    pub fn locked(&self) -> bool {
        !self.pin.is_empty()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Viewers {
    pub list: Vec<Viewer>,
    /// Profilul folosit ultima dată; cu el pornește aplicația.
    pub current: u32,
}
