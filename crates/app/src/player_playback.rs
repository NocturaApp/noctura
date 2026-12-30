//! Ce fac butoanele de redare: pornește sau pune pe pauză, sare înainte, înapoi
//! sau la o fracțiune din film și află unde a ajuns. Separat de `player.rs`, care
//! ține doar starea playerului și deschiderea lui.

use crate::player::PlayerState;

impl PlayerState {
    pub fn toggle_play(&mut self) {
        // De la final, „Redă” o ia de la capăt.
        if !self.playing && self.at_end() {
            self.seek(0.);
        }
        self.playing = !self.playing;
        // Pentru „trebuie apăsat de mai multe ori”: două rânduri la un click = dublu.
        eprintln!("noctura: redă/pauză → redă = {}", self.playing);
        if let Some(video) = &mut self.video {
            // „Redă” după avertismentul de film prea scurt: omul vrea să continue.
            if self.playing {
                self.notice = None;
            }
            match self.playing {
                true => video.play(),
                false => video.pause(),
            }
        }
    }

    /// Sare înainte (pozitiv) sau înapoi (negativ) cu `seconds` secunde.
    pub fn skip(&mut self, seconds: f64) {
        let target = self.position() + seconds;
        self.seek(target);
    }

    /// Sare la o fracțiune din film, între 0 și 1: un click pe bara de progres.
    pub fn seek_fraction(&mut self, fraction: f32) {
        let target = self.duration() * fraction.clamp(0., 1.) as f64;
        self.seek(target);
    }

    fn seek(&mut self, seconds: f64) {
        let end = self.duration();
        if let Some(video) = &mut self.video {
            video.seek(seconds.clamp(0., end));
        }
    }

    /// La finalul filmului playerul se oprește singur; trecem și noi pe pauză,
    /// ca butonul să arate „Redă” și comenzile să rămână pe ecran.
    pub fn stop_at_end(&mut self) {
        if self.playing && self.at_end() {
            self.playing = false;
        }
    }

    pub fn at_end(&self) -> bool {
        let end = self.duration();
        end > 0. && self.position() >= end - 0.1
    }

    pub fn position(&self) -> f64 {
        match &self.video {
            Some(video) => video.position(),
            None => 0.,
        }
    }

    pub fn duration(&self) -> f64 {
        match &self.video {
            Some(video) => video.duration(),
            None => 0.,
        }
    }
}
