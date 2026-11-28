//! Fereastra de detalii a unui titlu, ca parte din `Swell`: deschidere,
//! închidere, butoanele din ea și „Lista mea”, care trebuie ținută minte
//! și după ce fereastra se închide.

use gpui::{Context, Window};

use crate::details::DetailsState;
use crate::keep;
use crate::swell::Swell;

impl Swell {
    pub fn open_details(
        &mut self,
        name: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut state = DetailsState::new(name);
        state.details.watched = self.watched(name);
        state.in_list = self.my_list.contains(&name);
        state.keep = self.kept.iter().any(|kept| kept == name);
        self.details = Some(state);
        self.menu = None;
        window.focus(&self.details_focus);
        cx.notify();
    }

    pub fn close_details(&mut self, cx: &mut Context<Self>) {
        self.details = None;
        cx.notify();
    }

    /// Schimbă ceva în fereastra de detalii deschisă (un buton apăsat) și redesenează.
    pub fn change_details(&mut self, change: fn(&mut DetailsState), cx: &mut Context<Self>) {
        if let Some(state) = self.details.as_mut() {
            change(state);
            cx.notify();
        }
    }

    pub fn pick_version(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(state) = self.details.as_mut() {
            state.picked = index;
            cx.notify();
        }
    }

    /// Butonul +/✓: adaugă titlul deschis în „Lista mea” sau îl scoate.
    pub fn toggle_in_list(&mut self, cx: &mut Context<Self>) {
        let Some(state) = self.details.as_mut() else {
            return;
        };
        let name = state.details.name;
        state.in_list = !state.in_list;
        state.list_turn += 1;
        match state.in_list {
            true => self.my_list.push(name),
            false => self.my_list.retain(|n| *n != name),
        }
        cx.notify();
    }

    /// Butonul „Păstrează pe disc”: curățenia cache-ului nu mai atinge titlul. Lista
    /// se scrie pe disc imediat, ca alegerea să rămână și după repornire.
    pub fn toggle_keep(&mut self, cx: &mut Context<Self>) {
        let Some(state) = self.details.as_mut() else {
            return;
        };
        let name = state.details.name;
        state.keep = !state.keep;
        state.keep_turn += 1;
        match state.keep {
            true => self.kept.push(name.to_string()),
            false => self.kept.retain(|kept| kept != name),
        }
        keep::save(&self.kept);
        cx.notify();
    }
}
