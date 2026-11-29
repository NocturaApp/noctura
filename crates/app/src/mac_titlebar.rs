//! Pe macOS, butoanele roșu, galben și verde răspund la click doar în interiorul
//! barei de titlu, care are 28 px. Noi le coborâm la 30 px, la mijlocul meniului
//! de sus, așa că jumătatea lor de jos nu mai răspundea. O bară de unelte goală,
//! în stilul „unified”, face bara de titlu înaltă de 52 px, iar butoanele intră
//! în ea cu totul. Bara de unelte e invizibilă: titlul e transparent și gol.

// Macro-urile vechi ale crate-ului `objc` verifică o opțiune `cargo-clippy` pe
// care Rust nu o mai cunoaște; avertismentul e despre ele, nu despre codul nostru.
#![allow(unexpected_cfgs)]

use gpui::Window;
use objc::runtime::{BOOL, NO, Object, YES};
use objc::{class, msg_send, sel, sel_impl};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

/// `NSWindowToolbarStyleUnified` din AppKit: bara de titlu și cea de unelte
/// devin una singură, înaltă de 52 px.
const TOOLBAR_STYLE_UNIFIED: isize = 3;
/// `NSWindowTitleHidden`: cu bară de unelte, macOS ar afișa altfel „Noctura” sus.
const TITLE_HIDDEN: isize = 1;

pub fn make_titlebar_taller(window: &Window) {
    let Some(ns_window) = native_window(window) else {
        return;
    };
    // SIGURANȚĂ: fereastra tocmai a fost deschisă, pe firul principal; mesajele
    // sunt metode publice AppKit.
    unsafe {
        let toolbar: *mut Object = msg_send![class!(NSToolbar), new];
        let _: () = msg_send![ns_window, setToolbar: toolbar];
        let _: () = msg_send![ns_window, setToolbarStyle: TOOLBAR_STYLE_UNIFIED];
        let _: () = msg_send![ns_window, setTitleVisibility: TITLE_HIDDEN];
    }
}

/// Ascunde bara de unelte cât timp fereastra e în ecran complet și o arată la loc
/// după. Se cheamă la fiecare desenare; schimbă ceva doar când starea diferă.
pub fn hide_toolbar_in_fullscreen(window: &Window) {
    let Some(ns_window) = native_window(window) else {
        return;
    };
    let wanted = match window.is_fullscreen() {
        true => NO,
        false => YES,
    };
    // SIGURANȚĂ: fereastra e vie cât timp GPUI o desenează; mesaje publice AppKit.
    unsafe {
        let toolbar: *mut Object = msg_send![ns_window, toolbar];
        if toolbar.is_null() {
            return;
        }
        let visible: BOOL = msg_send![toolbar, isVisible];
        if visible != wanted {
            let _: () = msg_send![toolbar, setVisible: wanted];
        }
    }
}

/// `NSWindow`-ul din spatele ferestrei GPUI.
pub fn native_window(window: &Window) -> Option<*mut Object> {
    // `Window` are și o metodă proprie `window_handle()`; aici vrem pe cea din
    // `raw_window_handle`, care dă acces la vederea nativă.
    let handle = HasWindowHandle::window_handle(window).ok()?;
    let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
        return None;
    };
    // SIGURANȚĂ: `ns_view` e vederea vie a ferestrei; `window` e o metodă publică.
    unsafe {
        let view = appkit.ns_view.as_ptr() as *mut Object;
        Some(msg_send![view, window])
    }
}
