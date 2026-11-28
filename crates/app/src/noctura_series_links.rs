//! Legăturile ferestrei serialului cu restul aplicației: „Toate episoadele” din
//! detalii, episodul la care se deschid detaliile unui serial început și
//! „Păstrează serialul pe disc”, ținut în aceeași listă ca în detalii.

use gpui::{Context, Window};

use crate::history::source_of;
use crate::keep;
use crate::noctura::Noctura;
use crate::series_show::Show;

impl Noctura {
    /// „Toate episoadele” din detalii: serialul, cu metadatele deja aduse.
    pub fn show_from_details(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(state) = &self.details else {
            return;
        };
        let (item, meta) = (state.details.item.clone(), state.details.meta.clone());
        self.open_show(item, meta, window, cx);
    }

    /// Detaliile unui serial pornesc la episodul de la care continui, nu la primul.
    pub fn details_resume_episode(&mut self) {
        let Some(state) = &mut self.details else {
            return;
        };
        let mut show = Show::new(state.details.item.clone(), state.details.meta.clone());
        if let Some(library) = &self.library
            && let Ok(seen) = library.episodes_seen(source_of(&show.item), &show.item.id)
        {
            show.seen = seen;
        }
        if let Some(index) = show.resume_index() {
            state.episode = index;
        }
    }

    /// „Păstrează serialul pe disc”: ca butonul din detalii, după identificator.
    pub fn toggle_keep_show(&mut self, cx: &mut Context<Self>) {
        let Some(show) = &self.series.show else {
            return;
        };
        let id = show.item.id.to_string();
        match self.kept.contains(&id) {
            true => self.kept.retain(|kept| *kept != id),
            false => self.kept.push(id),
        }
        keep::save(&self.kept);
        cx.notify();
    }
}
