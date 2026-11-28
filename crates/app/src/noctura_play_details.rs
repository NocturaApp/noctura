//! „Redă” din fereastra de detalii. Întâi contează varianta aleasă de om pentru
//! titlu (`noctura_chosen.rs`). Altfel, un titlu de pe archive.org pornește
//! torrentul lui de acolo, care are mereu și sursa web, iar unul din add-on-uri
//! ia cel mai bun candidat (`noctura_pick.rs`), cu cursă dacă sunt mai mulți.

use gpui::{Context, Window};

use crate::catalog::Origin;
use crate::episode_ref::EpisodeRef;
use crate::noctura::Noctura;
use crate::noctura_versions::chosen_episode;

impl Noctura {
    pub fn play_details(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(version) = self.chosen_version() {
            eprintln!(
                "noctura: „Redă” ia varianta aleasă de tine: {}",
                version.label
            );
            self.play_with(version, window, cx);
            return;
        }
        let Some(state) = &self.details else {
            return;
        };
        match state.details.item.origin {
            Origin::Addon { .. } => self.play_best(window, cx),
            Origin::Archive => self.play_own_source(window, cx),
        }
    }

    /// Click pe caseta archive.org: titlul se întoarce la sursa lui implicită.
    pub fn play_archive(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.remember_choice(None);
        self.play_own_source(window, cx);
    }

    /// Cel mai bun candidat; fără niciunul, playerul spune să se aleagă o variantă.
    fn play_best(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ranked = self.ranked_versions();
        // Lista se scrie doar aici, la pornire, nu și când o cere fereastra de detalii.
        for candidate in &ranked {
            eprintln!(
                "noctura: candidat {} [{}] {}",
                candidate.score,
                candidate.addons.join(", "),
                candidate.version.label
            );
        }
        let Some(best) = ranked.first() else {
            self.play_own_source(window, cx);
            return;
        };
        // Cu mai mulți torente buni, primii pornesc în cursă (`noctura_race.rs`).
        self.racers = self.racers_of(&ranked);
        self.play_with(best.version.clone(), window, cx);
    }

    /// Titlul fără variantă de add-on. Un capitol de pe archive.org are fișierul
    /// lui în torrentul titlului.
    fn play_own_source(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(state) = &self.details else {
            return;
        };
        let mut item = state.details.item.clone();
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
