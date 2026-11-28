//! Comenzile simple ale playerului: pornește, pauză, sunet, salt și ce citim
//! înapoi (poziția, durata, cât s-a descărcat). Separat de `player_mpv.rs`, care
//! pornește mpv și aduce cadrele.

use crate::player_mpv::Video;

impl Video {
    pub fn play(&self) {
        self.set("pause", "no");
    }

    pub fn pause(&self) {
        self.set("pause", "yes");
    }

    pub fn set_muted(&self, muted: bool) {
        self.set("mute", if muted { "yes" } else { "no" });
    }

    /// Volumul, între 0 și 1; mpv îl vrea între 0 și 100.
    pub fn set_volume(&self, volume: f32) {
        self.set("volume", &format!("{:.0}", volume * 100.));
    }

    pub fn seek(&self, seconds: f64) {
        self.command(&["seek", &format!("{seconds:.2}"), "absolute"]);
    }

    pub fn position(&self) -> f64 {
        self.get_f64("time-pos")
    }

    /// Durata în secunde; 0 cât timp mpv încă n-a citit începutul fișierului.
    pub fn duration(&self) -> f64 {
        self.get_f64("duration")
    }

    /// Înălțimea imaginii în pixeli (1080 la un film 1080p); 0 până se citește filmul.
    pub fn height(&self) -> i64 {
        self.get_i64("height")
    }

    /// Lățimea imaginii; un film 1080p tăiat pentru ecran lat are 1920×804.
    pub fn width(&self) -> i64 {
        self.get_i64("width")
    }

    /// Ce s-a descărcat în fața redării, ca o singură porțiune (început, sfârșit).
    pub fn buffered(&self) -> Vec<(f64, f64)> {
        let now = self.position();
        let cached = self.get_f64("demuxer-cache-time");
        match cached > now {
            true => vec![(now, cached)],
            false => Vec::new(),
        }
    }

    /// mpv așteaptă: n-are încă fișierul (torrentul se pregătește), îl deschide,
    /// sare la altă poziție sau așteaptă să se descarce bucata de redat.
    pub fn waiting(&self) -> bool {
        self.get_flag("idle-active")
            || self.duration() <= 0.
            || self.get_flag("seeking")
            || self.get_flag("paused-for-cache")
    }
}
