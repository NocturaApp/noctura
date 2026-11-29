//! Dublul click pe bara de titlu mărește fereastra (sau o minimizează), după
//! preferința din macOS. Bara de titlu e transparentă și desenată de noi, deci
//! macOS nu vede clicul și îl tratăm noi.
//!
//! Funcția stă pe rădăcină, dar și pe straturile de sus care au `occlude()`
//! (meniul de pe Acasă): `occlude` oprește clicul înainte să ajungă la rădăcină.
//! Fără asta, pe Acasă dublul click nu făcea nimic, iar fereastra rămânea la
//! mărimea de pornire, cu o margine goală în stânga și în dreapta ecranului.

use gpui::{App, MouseDownEvent, Window, px};

/// Cât de sus se întinde zona barei de titlu, unde dublul click mărește fereastra.
/// E înălțimea barei de titlu pe macOS, cu bara de unelte goală din `mac_titlebar.rs`.
const TITLEBAR_HEIGHT: f32 = 52.;

pub fn zoom_on_double_click(event: &MouseDownEvent, window: &mut Window, _: &mut App) {
    if event.click_count == 2 && event.position.y < px(TITLEBAR_HEIGHT) {
        window.titlebar_double_click();
    }
}
