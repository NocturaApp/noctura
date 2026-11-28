//! Ce fac tastele de navigare: mută focusul pe ținta vecină sau o apasă. Prima
//! tastă după folosirea mouse-ului doar arată unde e focusul, fără să-l mute,
//! ca pe un televizor: altfel ar sări de pe un buton pe care nu-l vedeai.

use gpui::{App, ClickEvent, KeyboardButton, KeyboardClickEvent, Window};

use crate::focus_nav::{Target, targets};
use crate::focus_pick::{Dir, closest, first, toward, under};
use crate::focus_scroll::bring_into_view;
use crate::focus_state::{Nav, nav, set_nav};

/// Săgeată, stick sau cruce de pe gamepad.
pub fn step(dir: Dir, window: &mut Window) {
    let state = nav();
    let at = match (state.at, state.shown) {
        (Some(at), true) => at,
        _ => return show(window),
    };
    // La marginea ecranului nu mai e nimic în direcția aceea: focusul rămâne pe loc.
    if let Some(next) = toward(&targets(), at, dir) {
        focus(next, window);
    }
}

/// Enter, Space sau butonul A: face ce ar face un click pe țintă.
pub fn press(window: &mut Window, cx: &mut App) {
    let state = nav();
    let at = match (state.at, state.shown) {
        (Some(at), true) => at,
        _ => return show(window),
    };
    let Some(target) = closest(&targets(), at) else {
        return;
    };
    let click = ClickEvent::Keyboard(KeyboardClickEvent {
        button: KeyboardButton::Enter,
        bounds: target.bounds,
    });
    // Butoanele intră în `Noctura`, care acum e ocupat cu tasta; GPUI nu lasă de
    // două ori deodată, așa că apăsarea vine imediat după.
    window.defer(cx, move |window, cx| (target.press)(&click, window, cx));
}

/// Arată inelul: pe butonul de sub mouse, pe cel de data trecută sau pe primul.
fn show(window: &mut Window) {
    let all = targets();
    let found = match (under(&all, window.mouse_position()), nav().at) {
        (Some(target), _) => Some(target),
        (None, Some(at)) => closest(&all, at),
        (None, None) => first(&all),
    };
    if let Some(target) = found {
        focus(target, window);
    }
}

/// Pune focusul pe `target` și derulează cât s-o aducă în ecran; ținta se
/// mută odată cu conținutul, iar punctul cu focus o urmează.
fn focus(target: Target, window: &mut Window) {
    let moved = bring_into_view(&target);
    set_nav(Nav {
        at: Some(target.bounds.center() + moved),
        shown: true,
    });
    window.refresh();
}
