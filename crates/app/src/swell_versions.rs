//! Ce se întâmplă la click în lista de variante: alt episod (‹ ›) cere din nou
//! variantele, iar o variantă pornește playerul cu ea. „Redă” de sus, la un titlu
//! găsit într-un add-on, pornește cea mai bună variantă (`swell_pick.rs`).

use gpui::{Context, Window};

use crate::catalog::Origin;
use crate::episode_ref::EpisodeRef;
use crate::swell::Swell;
use crate::title_meta::Episode;
use crate::versions::{Version, with_version};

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
        self.play_with(version.clone(), window, cx);
    }

    /// Pornește titlul deschis în detalii cu varianta dată.
    fn play_with(&mut self, version: Version, window: &mut Window, cx: &mut Context<Self>) {
        let Some(state) = &self.details else {
            return;
        };
        let episode = chosen_episode(state.details.meta.as_ref(), state.episode);
        let item = with_version(&state.details.item, &version, episode.map(EpisodeRef::of));
        self.play(item, window, cx);
    }

    /// „Redă” din detalii: titlurile archive.org merg ca până acum; cele din add-on-uri
    /// iau cea mai bună variantă, iar fără ea playerul spune să se aleagă una.
    pub fn play_details(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(state) = &self.details else {
            return;
        };
        let mut item = state.details.item.clone();
        let ranked = self.ranked_versions();
        if let Origin::Addon { .. } = item.origin
            && let Some(best) = ranked.first()
        {
            // Cu mai mulți torente buni, primii pornesc în cursă (`swell_race.rs`).
            self.racers = self.racers_of(&ranked);
            self.play_with(best.version.clone(), window, cx);
            return;
        }
        // Un capitol de pe archive.org are fișierul lui în torrentul titlului.
        let episode = chosen_episode(state.details.meta.as_ref(), state.episode);
        if let Some(episode) = episode
            && let Some(file) = &episode.file
        {
            item.file = Some(file.clone().into());
            item.episode = Some(EpisodeRef::of(episode));
        }
        self.play(item, window, cx);
    }
}

pub fn chosen_episode(meta: Option<&crate::title_meta::Meta>, index: usize) -> Option<&Episode> {
    meta?.episodes.get(index)
}
