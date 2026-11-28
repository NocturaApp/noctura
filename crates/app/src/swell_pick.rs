//! Alegerea automată ca parte din `Swell`: ce știe fereastra de detalii despre
//! titlu (durata filmului sau a episodului ales) devine `Wanted`, iar variantele
//! venite de la add-on-uri se ordonează cu `pick::rank`. „Redă” pornește apoi
//! primul candidat, fără ca omul să citească lista.

use crate::details::DetailsState;
use crate::pick::{PREFERRED_QUALITY, Wanted, rank};
use crate::pick_group::Candidate;
use crate::swell::Swell;

impl Swell {
    /// Candidații buni ai titlului deschis, cel mai bun primul.
    pub fn ranked_versions(&self) -> Vec<Candidate> {
        let Some(state) = &self.details else {
            return Vec::new();
        };
        let mut wanted = Wanted {
            quality: PREFERRED_QUALITY,
            minutes: runtime(state),
            ..Wanted::default()
        };
        self.known_speeds(&mut wanted);
        let ranked = rank(&state.versions.list, &wanted);
        for candidate in &ranked {
            eprintln!(
                "swell: candidat {} [{}] {}",
                candidate.score,
                candidate.addons.join(", "),
                candidate.version.label
            );
        }
        ranked
    }
}

/// Durata episodului ales, la seriale, altfel a filmului.
fn runtime(state: &DetailsState) -> Option<u32> {
    let meta = state.details.meta.as_ref()?;
    match meta.episodes.get(state.episode) {
        Some(episode) => episode.minutes,
        None => meta.minutes,
    }
}
