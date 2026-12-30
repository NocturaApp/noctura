//! „Altă sursă” din player: aceeași poveste, alt fișier. Sursa nouă pornește de
//! la secunda la care ai rămas, în același player (ecran complet, sunet), și
//! rămâne alegerea omului pentru titlu, ca „Redă” s-o ia și data viitoare.

use gpui::{Context, Window};

use crate::noctura::Noctura;
use crate::versions::{Version, with_version};

/// Câte surse încap în panoul din player; după primele, scorul scade mult oricum.
pub const SHOWN: usize = 15;

impl Noctura {
    /// Cele mai bune surse ale titlului deschis în detalii, ca variante.
    pub fn player_sources(&self) -> Vec<Version> {
        let mut sources = Vec::new();
        for candidate in self.ranked_versions().into_iter().take(SHOWN) {
            sources.push(candidate.version);
        }
        sources
    }

    pub fn switch_source(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(player) = &self.player else {
            return;
        };
        let Some(version) = player.sources.get(index).cloned() else {
            return;
        };
        let at = player.position();
        eprintln!("noctura: altă sursă, de la {at:.0} s: {}", version.label);
        // Ca un click în detalii: rămâne alegerea omului, dacă nu e chiar a lui Noctura.
        self.remember_choice(Some(&version));
        // Sursa aleasă de mână nu mai intră în cursă cu celelalte.
        self.racers.clear();
        // Înainte de primul cadru poziția e 0: atunci fișierul nou pornește
        // de unde spune istoricul lui, ca orice film.
        let from = (at > 1.).then_some(at);
        self.replace_source(&version, from, window, cx);
        if let Some(player) = &mut self.player {
            player.by_hand = true;
        }
    }

    /// Același titlu, din altă sursă: tot ce ținea de player rămâne. O folosește și
    /// trecerea automată de la o sursă falsă (`noctura_fake_skip.rs`).
    pub fn replace_source(
        &mut self,
        version: &Version,
        start_from: Option<f64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(player) = &self.player else {
            return;
        };
        let item = with_version(&player.item, version, player.item.episode.clone());
        let (sources, short) = (player.sources.clone(), player.short.clone());
        let (back_to, picture) = (player.back_to, player.picture);
        let (minutes, skipped) = (player.minutes, player.skipped);
        // Același film: luminozitatea și contrastul reglate rămân (`player_picture.rs`).
        self.picture_next = Some((item.id.clone(), picture));
        self.close_player(window);
        self.play(item, window, cx);
        if let Some(player) = &mut self.player {
            player.sources = sources;
            player.short = short;
            player.skipped = skipped;
            player.back_to = back_to;
            player.minutes = minutes;
            player.start_from = start_from;
            // Din player în player, ca la schimbarea episodului.
            player.crossfade = false;
        }
    }
}
