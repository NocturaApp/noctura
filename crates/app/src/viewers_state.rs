//! Starea profilurilor din `Noctura`: lista, ce e voie la copii și ce se scrie
//! acum pe ecranul „Cine se uită?” (formularul de profil și PIN-ul).

use std::collections::HashSet;

use gpui::App;

use crate::catalog::Card;
use crate::text_input::TextField;
use crate::viewer::Viewers;

pub struct ViewersState {
    pub all: Viewers,
    /// Id-urile titlurilor potrivite, cât e deschis un profil „Copii” (`kids.rs`).
    pub allowed: HashSet<String>,
    /// Rezultatele căutării la copii care își așteaptă genurile (`kids_search.rs`).
    pub waiting: Vec<Card>,
    /// Pe ecranul „Cine se uită?”, un clic pe profil îl schimbă, nu îl deschide.
    pub managing: bool,
    pub form: ViewerForm,
    /// Unde voia omul să plece din profilul cu PIN; cât e `Some`, ecranul cere PIN-ul.
    pub leaving: Option<Leave>,
    pub pin: TextField,
    pub wrong_pin: bool,
    /// PIN-ul s-a dat o dată pe ecranul acesta; nu se mai cere până la alt profil.
    pub unlocked: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Leave {
    /// Alt profil, după id.
    To(u32),
    /// Gestionarea profilurilor (adăugat, schimbat, șters).
    Manage,
}

/// Formularul de profil nou sau de schimbat.
pub struct ViewerForm {
    pub open: bool,
    /// Profilul schimbat; `None` la unul nou.
    pub editing: Option<u32>,
    pub name: TextField,
    pub kids: bool,
    pub pin: TextField,
    /// Avatarul ales (`avatars.rs`); gol înseamnă inițiala.
    pub picture: String,
}

impl ViewersState {
    pub fn new(all: Viewers, cx: &mut App) -> Self {
        let form = ViewerForm {
            open: false,
            editing: None,
            name: TextField::new(cx, ""),
            kids: false,
            pin: TextField::secret(cx),
            picture: String::new(),
        };
        ViewersState {
            all,
            allowed: HashSet::new(),
            waiting: Vec::new(),
            managing: false,
            form,
            leaving: None,
            pin: TextField::secret(cx),
            wrong_pin: false,
            unlocked: false,
        }
    }
}
