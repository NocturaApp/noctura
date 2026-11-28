//! Cât loc are fereastra, ca ecranele să se așeze altfel pe un telefon ținut pe
//! orizontală (cam 844×390) sau într-o fereastră mică. Pe telefon aplicația merge
//! doar pe orizontală, deci locul care lipsește e mai ales pe înălțime.
//!
//! Mărimea se notează la începutul fiecărei desenări (în `noctura_render.rs`) și se
//! citește de oriunde, ca limba din `lang.rs`: așa nu trebuie trecută fereastra
//! prin fiecare funcție care desenează ceva.

use std::sync::atomic::{AtomicU32, Ordering};

use gpui::Window;

/// Mărimea ferestrei, în pixeli logici. Pornim cu o fereastră de birou.
static WIDTH: AtomicU32 = AtomicU32::new(1440);
static HEIGHT: AtomicU32 = AtomicU32::new(900);
/// Înălțimea ecranului în pixeli reali, pentru calitatea „Automată” (`quality.rs`).
static SCREEN: AtomicU32 = AtomicU32::new(1080);

/// Sub lățimea asta filele din meniul de sus nu mai încap și trec într-un meniu.
const COMPACT: u32 = 1000;
/// Sub înălțimea asta e un telefon pe orizontală: titluri și spații mai mici.
const SHORT: u32 = 560;

pub fn remember(window: &Window) {
    let size = window.viewport_size();
    WIDTH.store(f32::from(size.width) as u32, Ordering::Relaxed);
    HEIGHT.store(f32::from(size.height) as u32, Ordering::Relaxed);
}

/// Ecranul pe care stă fereastra, ca un ecran 4K să primească 4K.
pub fn remember_screen(window: &Window, cx: &gpui::App) {
    if let Some(display) = window.display(cx) {
        let height = f32::from(display.bounds().size.height) * window.scale_factor();
        SCREEN.store(height as u32, Ordering::Relaxed);
    }
}

pub fn screen_height() -> u32 {
    SCREEN.load(Ordering::Relaxed)
}

pub fn width() -> f32 {
    WIDTH.load(Ordering::Relaxed) as f32
}

pub fn height() -> f32 {
    HEIGHT.load(Ordering::Relaxed) as f32
}

pub fn compact() -> bool {
    WIDTH.load(Ordering::Relaxed) < COMPACT
}

pub fn short() -> bool {
    HEIGHT.load(Ordering::Relaxed) < SHORT
}

/// Marginea din stânga și din dreapta a conținutului.
pub fn side() -> f32 {
    match compact() {
        true => 24.,
        false => 48.,
    }
}

/// Alege mărimea după fereastră: `big` pe birou, `small` pe telefon (fereastră scundă).
pub fn pick(big: f32, small: f32) -> f32 {
    match short() {
        true => small,
        false => big,
    }
}
