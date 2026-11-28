//! Profilurile celor care se uită, ca la Netflix: numele, culoarea avatarului,
//! dacă e un profil „Copii” și folderul cu datele lui (gusturi, istoric, „Lista
//! mea”, limba). Le spunem „viewer”: `profile.rs` e deja profilul de gust al
//! recomandărilor, iar `Account` e contul serverului de acasă.

use serde::{Deserialize, Serialize};

/// Folderul în care stau profilurile adăugate, în folderul Noctura.
pub const PROFILES: &str = "profiles";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Viewer {
    pub id: u32,
    pub name: String,
    /// Locul culorii în `who_colors::COLORS`.
    pub color: usize,
    pub kids: bool,
    /// Gol înseamnă fără PIN. E o încuietoare pentru copii, nu o parolă de
    /// cont, deci stă ca text: un adult o poate citi oricum din fișier.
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

    /// Ieșirea din profil cere PIN-ul doar la un profil „Copii” cu PIN.
    pub fn locked(&self) -> bool {
        self.kids && !self.pin.is_empty()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Viewers {
    pub list: Vec<Viewer>,
    /// Profilul folosit ultima dată; cu el pornește aplicația.
    pub current: u32,
}
