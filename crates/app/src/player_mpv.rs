//! Playerul video, pe libmpv: redă aproape orice (MP4, MKV, AVI, subtitrări SRT și
//! ASS) pe Mac, Windows și Linux. Tot codul `unsafe` stă aici și în fișierele
//! `player_mpv_*.rs`; restul aplicației vede doar funcțiile sigure de mai jos
//! și din `player_mpv_controls.rs`.
//! Comenzile merg prin proprietățile mpv: `pause`, `mute`, `volume`, `time-pos`…

use std::sync::Arc;

use futures::channel::mpsc::UnboundedReceiver;
use gpui::{RenderImage, Window};

use crate::lang::current;
use crate::lang_audio::audio_codes;
use crate::player_mpv_ffi::*;
use crate::player_mpv_frame::Picture;
use crate::player_mpv_props::set_option;

/// Cel mai mare cadru pe care îl randăm; destul pentru un ecran obișnuit.
const MAX_WIDTH: f64 = 1920.;
const MAX_HEIGHT: f64 = 1080.;
/// Evenimentele mpv pe care le scriem în jurnal (`mpv_event_id` din client.h).
const FILE_LOADED: i32 = 8;
const PLAYBACK_RESTART: i32 = 21;

pub struct Video {
    /// Playerul mpv; îl folosesc și funcțiile din `player_mpv_props.rs`.
    pub(crate) mpv: *mut MpvHandle,
    picture: Picture,
    /// „Umple ecranul” (`player_fill.rs`): cadrul are forma ferestrei, iar mpv
    /// taie din film cât prisosește.
    fill: bool,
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
            Some(Video {
                mpv,
                picture,
                fill: false,
            })
        }
    }

    /// Încarcă filmul de la `url`, de la secunda `start_s` (unde ai rămas data
    /// trecută); dacă playerul nu e pe pauză, pornește imediat. Opțiunea `start`,
    /// pusă înainte de `loadfile`, face saltul înainte de primul cadru, deci merge și
    /// cu playerul pornit gol (`idle`), fără să așteptăm să se afle durata.
    pub fn load(&self, url: &str, start_s: f64) {
        self.set("start", &format!("{start_s:.2}"));
        // Pista audio după limbă, nu cea marcată implicită în fișier (`lang_audio.rs`).
        self.set("alang", audio_codes(current()));
        self.command(&["loadfile", url]);
    }

    /// Semnalul trimis de mpv la fiecare cadru nou; vezi `Noctura::play`.
    pub fn take_frame_signal(&mut self) -> Option<UnboundedReceiver<()>> {
        self.picture.take_signal()
    }

    /// Cadrul de desenat acum, dacă a sosit vreunul.
    pub fn frame(&mut self, window: &mut Window) -> Option<Arc<RenderImage>> {
        self.drain_events();
        let (width, height) = match self.fill {
            true => fill_size(window),
            false => self.frame_size(),
        };
        self.picture.frame(width, height, window)
    }

    /// Taie filmul cât să umple fereastra. Tăierea o face mpv (`panscan`), nu
    /// GPUI: el pune subtitrarea în partea care se vede, nu peste marginile tăiate.
    pub fn set_fill(&mut self, fill: bool) {
        self.fill = fill;
        self.set("panscan", if fill { "1.0" } else { "0.0" });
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
            if event.is_null() {
                return;
            }
            // În jurnal, ca o pornire lentă să arate cât a stat mpv după ce a primit adresa.
            match unsafe { *event } {
                0 => return,
                FILE_LOADED => eprintln!("noctura: mpv a deschis filmul"),
                PLAYBACK_RESTART => eprintln!("noctura: mpv redă"),
                _ => {}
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

/// Un cadru cu forma ferestrei, cât încape în 1920×1080 (vezi `Video::set_fill`).
fn fill_size(window: &Window) -> (usize, usize) {
    let view = window.viewport_size();
    let (width, height) = (f64::from(view.width), f64::from(view.height));
    if width <= 0. || height <= 0. {
        return (0, 0);
    }
    let scale = (MAX_WIDTH / width).min(MAX_HEIGHT / height);
    let width = (width * scale) as usize / 16 * 16;
    (width, (height * scale) as usize)
}
