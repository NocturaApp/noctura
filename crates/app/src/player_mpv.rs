//! Playerul video, pe libmpv: redă aproape orice (MP4, MKV, AVI, subtitrări SRT și
//! ASS) pe Mac, Windows și Linux. Tot codul `unsafe` stă aici și în
//! `player_mpv_frame.rs`; restul aplicației vede doar funcțiile sigure de mai jos.
//! Comenzile merg prin proprietățile mpv: `pause`, `mute`, `volume`, `time-pos`…

use std::sync::Arc;

use futures::channel::mpsc::UnboundedReceiver;
use gpui::{RenderImage, Window};

use crate::player_mpv_ffi::*;
use crate::player_mpv_frame::Picture;
use crate::player_mpv_props::set_option;

/// Cel mai mare cadru pe care îl randăm; destul pentru un ecran obișnuit.
const MAX_WIDTH: f64 = 1920.;
const MAX_HEIGHT: f64 = 1080.;

pub struct Video {
    /// Playerul mpv; îl folosesc și funcțiile din `player_mpv_props.rs`.
    pub(crate) mpv: *mut MpvHandle,
    picture: Picture,
}

impl Video {
    /// Pornește playerul, încă fără film: filmul vine cu `load`, poate abia după
    /// câteva secunde (torrentul). `None` dacă libmpv nu pornește.
    pub fn open() -> Option<Video> {
        // SAFETY: opțiunile se pun înainte de `mpv_initialize`, cum cere mpv.
        unsafe {
            let mpv = mpv_create();
            if mpv.is_null() {
                return None;
            }
            // Imaginea vine la noi prin API-ul de randare, nu într-o fereastră a mpv.
            set_option(mpv, "vo", "libmpv");
            // La final rămâne ultimul cadru pe ecran, în loc să se închidă filmul.
            set_option(mpv, "keep-open", "yes");
            set_option(mpv, "ytdl", "no");
            // Fără film, mpv așteaptă comanda `loadfile` în loc să se oprească.
            set_option(mpv, "idle", "yes");
            let picture = match mpv_initialize(mpv) {
                0.. => Picture::new(mpv),
                _ => None,
            };
            let Some(picture) = picture else {
                mpv_terminate_destroy(mpv);
                return None;
            };
            Some(Video { mpv, picture })
        }
    }

    /// Încarcă filmul de la `url`, de la secunda `start_s` (unde ai rămas data
    /// trecută); dacă playerul nu e pe pauză, pornește imediat. Opțiunea `start`,
    /// pusă înainte de `loadfile`, face saltul înainte de primul cadru, deci merge și
    /// cu playerul pornit gol (`idle`), fără să așteptăm să se afle durata.
    pub fn load(&self, url: &str, start_s: f64) {
        self.set("start", &format!("{start_s:.2}"));
        self.command(&["loadfile", url]);
    }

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

    /// Ce s-a descărcat în fața redării, ca o singură porțiune (început, sfârșit).
    pub fn buffered(&self) -> Vec<(f64, f64)> {
        let now = self.position();
        let cached = self.get_f64("demuxer-cache-time");
        match cached > now {
            true => vec![(now, cached)],
            false => Vec::new(),
        }
    }

    /// Semnalul trimis de mpv la fiecare cadru nou; vezi `Swell::play`.
    pub fn take_frame_signal(&mut self) -> Option<UnboundedReceiver<()>> {
        self.picture.take_signal()
    }

    /// Cadrul de desenat acum, dacă a sosit vreunul.
    pub fn frame(&mut self, window: &mut Window) -> Option<Arc<RenderImage>> {
        self.drain_events();
        let (width, height) = self.frame_size();
        self.picture.frame(width, height, window)
    }

    /// Înainte de închidere: scoate ultimul cadru din memoria GPU a ferestrei.
    pub fn forget_frame(&mut self, window: &mut Window) {
        self.picture.forget(window);
    }

    /// Mărimea filmului, micșorată să încapă în 1920×1080. Lățimea e multiplu de
    /// 16, ca rândurile să fie aliniate cum îi place mpv (merge mai repede).
    fn frame_size(&self) -> (usize, usize) {
        let width = self.get_i64("dwidth") as f64;
        let height = self.get_i64("dheight") as f64;
        if width <= 0. || height <= 0. {
            return (0, 0);
        }
        let scale = (MAX_WIDTH / width).min(MAX_HEIGHT / height).min(1.);
        let width = (width * scale) as usize / 16 * 16;
        (width, (height * scale) as usize)
    }

    /// mpv ține evenimentele într-o coadă; nu le folosim, dar o golim ca să nu se umple.
    fn drain_events(&self) {
        loop {
            // SAFETY: cu timeout 0 funcția nu așteaptă; pointerul e valid până la următorul apel.
            let event = unsafe { mpv_wait_event(self.mpv, 0.) };
            if event.is_null() || unsafe { *event } == 0 {
                return;
            }
        }
    }
}

/// Închiderea oprește filmul și sunetul. Contextul de randare trebuie eliberat
/// înaintea playerului, cum cere mpv.
impl Drop for Video {
    fn drop(&mut self) {
        // SAFETY: `free` o singură dată, apoi playerul; nimic nu le mai folosește.
        unsafe {
            self.picture.free();
            mpv_terminate_destroy(self.mpv);
        }
    }
}
