//! Outro-ul de final ca parte din `Noctura` (starea lui e în `finale.rs`): aflăm
//! o dată pe secundă, odată cu „Urmează”, dacă episodul pornit e ultimul din
//! serial, iar nota dată acolo merge în gusturi, ca din fereastra de detalii.

use gpui::Context;

use crate::noctura::Noctura;
use crate::taste::now_secs;
use crate::thumb::{Thumb, after_press};

impl Noctura {
    /// Din `next_tick`. Lista serialului o aduce `find_next`, dacă lipsește.
    pub fn note_finale(&mut self) {
        let Some(player) = &self.player else {
            return;
        };
        let Some(current) = &player.item.episode else {
            return;
        };
        if player.finale.last {
            return;
        }
        let Some(show) = &self.series.show else {
            return;
        };
        if show.item.id != player.item.id || !show.is_last(current) {
            return;
        }
        eprintln!(
            "noctura: ultimul episod din {}, la final apare outro-ul",
            show.item.name
        );
        let thumb = self.taste.thumb_of(&show.item.id);
        if let Some(player) = &mut self.player {
            player.finale.last = true;
            player.finale.thumb = thumb;
        }
    }

    pub fn rate_finale(&mut self, pressed: Thumb, cx: &mut Context<Self>) {
        let Some(player) = &mut self.player else {
            return;
        };
        let finale = &mut player.finale;
        finale.thumb = after_press(finale.thumb, pressed);
        // Doar butonul apăsat pornește animația din nou.
        match pressed {
            Thumb::Down => finale.down_turn += 1,
            _ => finale.up_turn += 1,
        }
        let thumb = finale.thumb;
        let item = player.item.clone();
        self.taste.rate(&item.id, &item.name, thumb, now_secs());
        self.learn_film(&item);
        self.save_taste_soon();
        cx.notify();
    }

    /// „Vezi genericul”: outro-ul se ascunde, iar filmul merge mai departe.
    pub fn watch_credits(&mut self, cx: &mut Context<Self>) {
        if let Some(player) = &mut self.player {
            player.finale.dismissed = true;
            player.wake();
        }
        cx.notify();
    }
}
