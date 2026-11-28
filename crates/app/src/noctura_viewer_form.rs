//! Formularul de profil ca parte din `Noctura`: deschis gol sau cu datele unui
//! profil, salvat în `viewers.json` și ștergerea unui profil, cu tot folderul lui.

use gpui::{Context, Window};

use crate::noctura::Noctura;
use crate::viewer_path::noctura_root;
use crate::viewers_disk::{remove_folder, save};

impl Noctura {
    /// `None` deschide formularul unui profil nou.
    pub fn open_viewer_form(
        &mut self,
        id: Option<u32>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.needs_pin() {
            self.manage_viewers(window, cx);
            return;
        }
        let viewer = id.and_then(|id| self.viewers.all.get(id)).cloned();
        let (name, kids, pin) = match &viewer {
            Some(viewer) => (viewer.name.clone(), viewer.kids, viewer.pin.clone()),
            None => (String::new(), false, String::new()),
        };
        let form = &mut self.viewers.form;
        form.editing = id;
        form.name.text = name;
        form.kids = kids;
        form.pin.text = pin;
        form.open = true;
        window.focus(&self.viewers.form.name.focus);
        cx.notify();
    }

    /// Un nume gol nu face profil: formularul rămâne deschis.
    pub fn save_viewer_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let form = &self.viewers.form;
        let name = form.name.text.trim().to_string();
        if name.is_empty() {
            return;
        }
        let (kids, editing) = (form.kids, form.editing);
        // PIN-ul are rost doar la copii.
        let pin = match kids {
            true => form.pin.text.clone(),
            false => String::new(),
        };
        match editing {
            Some(id) => self.viewers.all.edit(id, &name, kids, &pin),
            None => {
                self.viewers.all.add(&name, kids, &pin);
            }
        }
        save(&noctura_root(), &self.viewers.all);
        self.viewers.form.open = false;
        // Profilul de acum s-a schimbat (poate a devenit „Copii”): îl refacem.
        if editing == Some(self.viewers.all.current) {
            self.reload_viewer(cx);
        }
        window.blur();
        cx.notify();
    }

    pub fn remove_viewer(&mut self, id: u32, window: &mut Window, cx: &mut Context<Self>) {
        let was_current = id == self.viewers.all.current;
        let Some(gone) = self.viewers.all.remove(id) else {
            return;
        };
        save(&noctura_root(), &self.viewers.all);
        self.viewers.form.open = false;
        // Întâi în alt profil, ca biblioteca celui șters să fie închisă.
        if was_current {
            self.reload_viewer(cx);
        }
        remove_folder(&noctura_root(), &gone);
        window.blur();
        cx.notify();
    }
}
