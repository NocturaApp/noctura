//! Ce se întâmplă la un clic pe „Cine se uită?” și în meniul avatarului:
//! intrarea în alt profil, gestionarea profilurilor și cererea de PIN. Dintr-un
//! profil „Copii” cu PIN nu se pleacă fără PIN; în același profil se intră liber.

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
        if id == self.viewers.all.current {
            self.open_tab(Screen::Home, window, cx);
            return;
        }
        match self.needs_pin() {
            true => self.ask_pin(Leave::To(id), window, cx),
            false => self.use_viewer(id, window, cx),
        }
    }

    /// „Gestionează profilurilor” și „Gata”, pe rând.
    pub fn manage_viewers(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.viewers.managing && self.needs_pin() {
            self.ask_pin(Leave::Manage, window, cx);
            return;
        }
        self.viewers.managing = !self.viewers.managing;
        cx.notify();
    }

    pub fn check_pin(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let right = self.viewers.pin.text.trim() == self.viewers.all.now().pin;
        self.viewers.pin.text.clear();
        self.viewers.wrong_pin = !right;
        if !right {
            cx.notify();
            return;
        }
        self.viewers.unlocked = true;
        match self.viewers.leaving.take() {
            Some(Leave::To(id)) => self.use_viewer(id, window, cx),
            Some(Leave::Manage) => self.manage_viewers(window, cx),
            None => cx.notify(),
        }
    }

    /// Profilul de acum e „Copii” cu PIN, iar PIN-ul nu s-a dat încă.
    pub fn needs_pin(&self) -> bool {
        self.viewers.all.now().locked() && !self.viewers.unlocked
    }

    fn ask_pin(&mut self, leave: Leave, window: &mut Window, cx: &mut Context<Self>) {
        if self.screen != Screen::Viewers {
            self.show_viewers(false, window, cx);
        }
        self.viewers.leaving = Some(leave);
        self.viewers.wrong_pin = false;
        window.focus(&self.viewers.pin.focus);
        cx.notify();
    }
}
