//! Inelul coral din jurul țintei cu focus. Se desenează după tot restul
//! (`deferred`, cu prioritatea cea mai mare), deci deasupra meniurilor și a
//! ferestrelor și după ce toate țintele s-au notat. Tot aici aflăm când se
//! mișcă mouse-ul sau degetul: atunci inelul dispare, ca să nu fie două focusuri.

use gpui::{
    App, BorderStyle, Bounds, Deferred, DispatchPhase, MouseDownEvent, MouseMoveEvent, Pixels,
    Styled, Window, canvas, deferred, px, quad, rgb, transparent_black,
};

use crate::focus_nav::{layers, targets};
use crate::focus_pick::closest;
use crate::focus_state::{follow_layers, nav, set_nav};
use crate::theme::ACCENT;

/// Peste fereastra de detalii (3) și peste meniuri (1 și 2).
const PRIORITY: usize = 10;

pub fn focus_ring() -> Deferred {
    deferred(canvas(find, paint).absolute()).with_priority(PRIORITY)
}

/// Regăsește ținta cu focus în desenarea asta: butoanele s-au refăcut, poate
/// s-au și mutat puțin, iar punctul cu focus trece pe centrul celei mai apropiate.
fn find(_: Bounds<Pixels>, _: &mut Window, _: &mut App) -> Option<Bounds<Pixels>> {
    // Întâi straturile: la închiderea unuia, punctul revine pe butonul care l-a deschis.
    follow_layers(layers());
    let mut state = nav();
    if !state.shown {
        return None;
    }
    let target = closest(&targets(), state.at?)?;
    state.at = Some(target.bounds.center());
    set_nav(state);
    Some(target.bounds)
}

fn paint(_: Bounds<Pixels>, ring: Option<Bounds<Pixels>>, window: &mut Window, _: &mut App) {
    let Some(bounds) = ring else {
        return;
    };
    hide_on_mouse(window);
    // Inelul stă puțin în afara țintei, ca să nu acopere marginea butonului.
    window.paint_quad(quad(
        bounds.dilate(px(3.)),
        px(10.),
        transparent_black(),
        px(2.),
        rgb(ACCENT),
        BorderStyle::Solid,
    ));
}

/// Mișcarea mouse-ului sau o atingere ascunde inelul până la tasta următoare.
fn hide_on_mouse(window: &mut Window) {
    window.on_mouse_event(|_: &MouseMoveEvent, phase, window, _| {
        if phase == DispatchPhase::Bubble {
            hide(window);
        }
    });
    window.on_mouse_event(|_: &MouseDownEvent, phase, window, _| {
        if phase == DispatchPhase::Bubble {
            hide(window);
        }
    });
}

fn hide(window: &mut Window) {
    let mut state = nav();
    if state.shown {
        state.shown = false;
        set_nav(state);
        window.refresh();
    }
}
