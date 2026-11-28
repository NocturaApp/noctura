//! „Altă sursă” din player: aceeași poveste, alt fișier. Sursa nouă pornește de
//! la secunda la care ai rămas, în același player (ecran complet, sunet), și
//! rămâne alegerea omului pentru titlu, ca „Redă” s-o ia și data viitoare.

use gpui::{Context, Window};

use crate::history::source_of;
use crate::noctura::Noctura;
use crate::pick_group::key;
use crate::versions::{Version, with_version};

/// Câte surse încap în panoul din player; după primele, scorul scade mult oricum.
const SHOWN: usize = 15;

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
        let item = with_version(&player.item, &version, player.item.episode.clone());
        let (sources, back_to, at) = (player.sources.clone(), player.back_to, player.position());
        eprintln!("noctura: altă sursă, de la {at:.0} s: {}", version.label);
        if let Some(library) = &self.library
            && let Err(error) =
                library.choose_version(source_of(&item), &item.id, &key(&version.play))
        {
            eprintln!("noctura: nu pot ține minte varianta aleasă: {error:#}");
        }
        // Sursa aleasă de mână nu mai intră în cursă cu celelalte.
        self.racers.clear();
        self.close_player(window);
        self.play(item, window, cx);
        if let Some(player) = &mut self.player {
            player.sources = sources;
            player.back_to = back_to;
            // Înainte de primul cadru poziția e 0: atunci fișierul nou pornește
            // de unde spune istoricul lui, ca orice film.
            if at > 1. {
                player.start_from = Some(at);
            }
            // Din player în player, ca la schimbarea episodului.
            player.crossfade = false;
        }
    }
}
