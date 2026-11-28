//! Ce s-a descărcat deja din film: porțiunile de pe bara de progres și câte
//! secunde sunt pregătite în fața redării, pentru panoul cu detaliile stream-ului.

use crate::player::PlayerState;

impl PlayerState {
    /// Porțiunile descărcate, ca fracțiuni (început, sfârșit) din film.
    pub fn buffered(&self) -> Vec<(f32, f32)> {
        let end = self.duration();
        let mut parts = Vec::new();
        let Some(video) = &self.video else {
            return parts;
        };
        // Cât timp durata nu e cunoscută, nu avem față de ce să împărțim.
        if end <= 0. {
            return parts;
        }
        for (start, stop) in video.buffered() {
            parts.push(((start / end) as f32, (stop / end) as f32));
        }
        parts
    }

    /// Câte secunde sunt descărcate în fața redării: din porțiunea în care suntem.
    pub fn ready_ahead(&self) -> f64 {
        let now = self.position();
        let Some(video) = &self.video else {
            return 0.;
        };
        for (start, stop) in video.buffered() {
            if start <= now && now <= stop {
                return stop - now;
            }
        }
        0.
    }
}
