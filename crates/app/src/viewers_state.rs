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
    /// Unde voia omul să ajungă într-un profil cu PIN; cât e `Some`, ecranul cere PIN-ul.
    pub leaving: Option<Leave>,
    pub pin: TextField,
    pub wrong_pin: bool,
    /// Omul e chiar în profilul de acum: a intrat cu PIN-ul lui, sau profilul n-are
    /// PIN. La pornire, un profil cu PIN e doar ales, nu și intrat.
    pub entered: bool,
    /// Profilul al cărui PIN s-a dat ca să fie schimbat; nu se mai cere până la alt profil.
    pub unlocked: Option<u32>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Leave {
    /// Intrarea într-un profil, după id.
    To(u32),
    /// Formularul unui profil, ca să fie schimbat sau șters.
    Edit(u32),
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
        let entered = !all.now().locked();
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
            entered,
            unlocked: None,
        }
    }
}
