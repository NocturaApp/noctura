//! Ce se întâmplă la click în lista de variante: alt episod (‹ ›) cere din nou
//! variantele, iar o variantă pornește playerul cu ea. „Redă” de sus, la un titlu
//! găsit într-un add-on, pornește prima variantă care se poate reda aici.

use gpui::{Context, Window};

use crate::catalog::Origin;
use crate::swell::Swell;
use crate::title_meta::Episode;
use crate::versions::with_version;

impl Swell {
    /// Mută episodul ales cu `step` (-1 sau +1), în limitele listei.
    pub fn step_episode(&mut self, step: isize, cx: &mut Context<Self>) {
        let Some(state) = &mut self.details else {
            return;
        };
        let Some(meta) = &state.details.meta else {
            return;
        };
        let wanted = state.episode as isize + step;
        if wanted < 0 || wanted as usize >= meta.episodes.len() {
            return;
        }
        state.episode = wanted as usize;
        self.fetch_streams(cx);
        cx.notify();
    }

    pub fn play_version(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(state) = &self.details else {
            return;
        };
        let Some(version) = state.versions.list.get(index) else {
            return;
        };
        let episode = chosen_episode(state.details.meta.as_ref(), state.episode);
        let item = with_version(&state.details.item, version, episode.map(episode_tag));
        self.play(item, window, cx);
    }

    /// „Redă” din detalii: titlurile archive.org merg ca până acum; cele din add-on-uri
    /// iau prima variantă bună, iar fără ea playerul spune să se aleagă una.
    pub fn play_details(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(state) = &self.details else {
            return;
        };
        let item = state.details.item.clone();
        if let Origin::Addon { .. } = item.origin {
            let first = state
                .versions
                .list
                .iter()
                .position(|version| version.playable());
            if let Some(index) = first {
                self.play_version(index, window, cx);
                return;
            }
        }
        self.play(item, window, cx);
    }
}

pub fn chosen_episode(meta: Option<&crate::title_meta::Meta>, index: usize) -> Option<&Episode> {
    meta?.episodes.get(index)
}

/// „S1 E4”, scurt, pentru numele din player și pentru selectorul de episoade.
pub fn episode_tag(episode: &Episode) -> String {
    format!("S{} E{}", episode.season, episode.number)
}
