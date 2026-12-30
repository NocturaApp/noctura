//! O sursă falsă nu e treaba omului: Noctura trece singură la următoarea bună, cu
//! aceleași reguli ca „Redă” (ordinea din `pick::rank` și cursa). Sursa falsă nu
//! rămâne nici în „Altă sursă”. Un film din istoric n-are lista surselor la
//! îndemână, deci îl pornim din nou ca de pe Acasă, unde sursele se caută.
//! Mesajul de eroare apare abia când nu mai e nimic de încercat.

use gpui::{AnyWindowHandle, Context, Window};
use noctura_addons::Play;
use noctura_torrent::Route;

use crate::fakes::without_fakes;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::noctura_hero_play::in_window;
use crate::pick_group::{Candidate, key};
use crate::versions::Version;

const SKIPPED: &str = "Sursa era falsă. Am trecut la alta.";

impl Noctura {
    /// `true` dacă altă sursă pornește în locul celei din player.
    pub fn skip_fake(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(player) = &self.player else {
            return false;
        };
        let Some(handle) = player.window else {
            return false;
        };
        let mut known = self.fakes.clone();
        known.extend(player.short.clone());
        let left = others(&player.sources, player.item.stream.as_ref(), &known);
        // Un link direct trece pe lângă VPN, deci cu protecția pornită n-ar merge.
        let mut allowed = left.clone();
        if self.network.route != Route::Direct {
            allowed.retain(|version| matches!(version.play, Play::Torrent { .. }));
        }
        let ranked = self.rank_versions(&allowed, player.minutes);
        // Fără sursa asta în item, a doua pornire nu poate da tot de ea.
        let from_history = player.sources.is_empty()
            && player.skipped == 0
            && player.short.is_empty()
            && player.item.stream.is_some();
        if ranked.is_empty() {
            if from_history {
                self.search_again(handle, cx);
            }
            return from_history;
        }
        let visit = self.visit;
        in_window(handle, cx, move |noctura, window, cx| {
            // Între timp omul a ieșit din player sau a ales el altceva.
            if noctura.visit == visit {
                noctura.play_next_source(left, ranked, window, cx);
            }
        });
        true
    }

    fn play_next_source(
        &mut self,
        left: Vec<Version>,
        ranked: Vec<Candidate>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (Some(best), Some(player)) = (ranked.first(), &mut self.player) else {
            return;
        };
        eprintln!("noctura: sursă falsă, trec la {}", best.version.label);
        // Minutele văzute din fals nu sunt ale filmului: nu intră în istoric.
        player.file_id = None;
        player.sources = left;
        player.skipped += 1;
        // Secunda cerută la pornire rămâne; poziția din fals nu înseamnă nimic.
        let from = player.start_from;
        let version = best.version.clone();
        self.racers = self.racers_of(&ranked);
        self.replace_source(&version, from, window, cx);
        if let Some(player) = &mut self.player {
            player.flash("info", tr(SKIPPED).to_string());
        }
        cx.notify();
    }

    /// Filmul pornit din istoric: înapoi, apoi „Redă” ca de pe Acasă.
    fn search_again(&mut self, handle: AnyWindowHandle, cx: &mut Context<Self>) {
        let visit = self.visit;
        in_window(handle, cx, move |noctura, window, cx| {
            let Some(player) = &mut noctura.player else {
                return;
            };
            if noctura.visit != visit {
                return;
            }
            player.file_id = None;
            let mut item = player.item.clone();
            item.stream = None;
            eprintln!("noctura: sursa din istoric e falsă, caut alta");
            noctura.leave_player(window, cx);
            noctura.play_hero(item, window, cx);
        });
    }
}

/// Sursele rămase: fără cea din player și fără cele știute ca false.
pub fn others(sources: &[Version], current: Option<&Play>, fakes: &[String]) -> Vec<Version> {
    let mut left = without_fakes(sources, fakes);
    if let Some(current) = current {
        left.retain(|version| key(&version.play) != key(current));
    }
    left
}
