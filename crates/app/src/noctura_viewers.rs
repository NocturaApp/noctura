//! Ce se întâmplă la un clic pe „Cine se uită?” și în meniul avatarului:
//! intrarea în alt profil, gestionarea profilurilor și cererea de PIN. Ca la
//! Netflix, un profil cu PIN îl cere la intrare și când îl schimbă cineva din
//! alt profil; din profilul „Copii” nu se adaugă și nu se schimbă profiluri.
//! Merge și fără server: PIN-ul stă cu profilul, în `viewers.json`.

use gpui::{Context, Window};

use crate::noctura::{Noctura, Screen};
use crate::viewers_state::Leave;

impl Noctura {
    /// Din meniul avatarului: ecranul „Cine se uită?”, cu dalele profilurilor.
    pub fn show_viewers(&mut self, managing: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.viewers.form.open = false;
        self.viewers.leaving = None;
        self.viewers.managing = false;
        self.go(Screen::Viewers, window, cx);
        if managing {
            self.manage_viewers(window, cx);
        }
    }

    pub fn pick_viewer(&mut self, id: u32, window: &mut Window, cx: &mut Context<Self>) {
        if id == self.viewers.all.current && self.viewers.entered {
            self.open_tab(Screen::Home, window, cx);
            return;
        }
        let locked = self.viewers.all.get(id).is_some_and(|viewer| viewer.locked());
        match locked {
            true => self.ask_pin(Leave::To(id), window, cx),
            false => self.use_viewer(id, window, cx),
        }
    }

    /// „Gestionează profilurile” și „Gata”, pe rând. La copii butonul nici nu apare.
    pub fn manage_viewers(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        if self.kids() && !self.viewers.managing {
            return;
        }
        self.viewers.managing = !self.viewers.managing;
        cx.notify();
    }

    /// Formularul unui profil cu PIN cere întâi PIN-ul lui, dacă omul nu e chiar în el.
    pub fn needs_pin_to_edit(&self, id: u32) -> bool {
        let Some(viewer) = self.viewers.all.get(id) else {
            return false;
        };
        let own = id == self.viewers.all.current && self.viewers.entered;
        viewer.locked() && !own && self.viewers.unlocked != Some(id)
    }

    pub fn check_pin(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(leave) = self.viewers.leaving else {
            return;
        };
        let id = match leave {
            Leave::To(id) | Leave::Edit(id) => id,
        };
        let pin = self.viewers.all.get(id).map(|viewer| viewer.pin.clone());
        let right = pin.is_some_and(|pin| self.viewers.pin.text.trim() == pin);
        self.viewers.pin.text.clear();
        self.viewers.wrong_pin = !right;
        if !right {
            cx.notify();
            return;
        }
        self.viewers.leaving = None;
        self.viewers.unlocked = Some(id);
        match leave {
            Leave::To(id) => self.use_viewer(id, window, cx),
            Leave::Edit(id) => self.open_viewer_form(Some(id), window, cx),
        }
    }

    pub fn ask_pin(&mut self, leave: Leave, window: &mut Window, cx: &mut Context<Self>) {
        if self.screen != Screen::Viewers {
            self.show_viewers(false, window, cx);
        }
        self.viewers.leaving = Some(leave);
        self.viewers.wrong_pin = false;
        window.focus(&self.viewers.pin.focus);
        cx.notify();
    }
}
