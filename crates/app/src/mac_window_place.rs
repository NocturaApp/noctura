//! Pe macOS, fereastra se deschide în partea liberă a ecranului: sub bara de meniu
//! și deasupra Dock-ului. GPUI o centrează pe tot ecranul, așa că o fereastră înaltă
//! cât spațiul liber (cum rămâne după ce o mărești) pornea cu 27 px mai jos, cu
//! partea de jos sub Dock: părea că înălțimea nu se ține minte, deși se ținea.

// Macro-urile vechi ale crate-ului `objc` verifică o opțiune `cargo-clippy` pe
// care Rust nu o mai cunoaște; avertismentul e despre ele, nu despre codul nostru.
#![allow(unexpected_cfgs)]

use gpui::Window;
use objc::runtime::{Object, YES};
use objc::{msg_send, sel, sel_impl};

/// `NSRect` din AppKit: colțul din stânga-jos și mărimea, în puncte.
#[repr(C)]
#[derive(Clone, Copy)]
struct Rect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

pub fn place_in_free_area(window: &Window) {
    let Some(ns_window) = crate::mac_titlebar::native_window(window) else {
        return;
    };
    // SIGURANȚĂ: fereastra tocmai a fost deschisă, pe firul principal; mesajele
    // sunt metode publice AppKit.
    unsafe {
        let screen: *mut Object = msg_send![ns_window, screen];
        if screen.is_null() {
            return;
        }
        let free: Rect = msg_send![screen, visibleFrame];
        let frame: Rect = msg_send![ns_window, frame];
        let placed = centered_in(frame, free);
        let _: () = msg_send![ns_window, setFrame: placed display: YES];
    }
}

/// Fereastra, cel mult cât spațiul liber, la mijlocul lui.
fn centered_in(frame: Rect, free: Rect) -> Rect {
    let width = frame.width.min(free.width);
    let height = frame.height.min(free.height);
    Rect {
        x: free.x + (free.width - width) / 2.,
        y: free.y + (free.height - height) / 2.,
        width,
        height,
    }
}
