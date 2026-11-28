//! Meniul aplicației și scurtăturile globale (Cmd+Q, Ctrl+Cmd+F). Stă separat de
//! `main.rs`, ca pornirea aplicației să se citească fără detaliile meniului.

use gpui::{App, KeyBinding, Menu, MenuItem, actions};

// Acțiunile globale, din meniu sau de la tastatură: Cmd+Q închide aplicația, iar
// Ctrl+Cmd+F intră sau iese din ecran complet, ca în orice aplicație de Mac.
actions!(swell, [Quit, ToggleFullScreen]);

/// Leagă acțiunile de taste și pune meniul aplicației în bara de sus.
pub fn set_up_menus(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.on_action(|_: &ToggleFullScreen, cx| toggle_fullscreen(cx));
    cx.bind_keys([
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("ctrl-cmd-f", ToggleFullScreen, None),
    ]);
    cx.set_menus(vec![
        Menu {
            name: "Swell".into(),
            items: vec![MenuItem::action("Ieși din Swell", Quit)],
        },
        Menu {
            name: "Fereastră".into(),
            items: vec![MenuItem::action("Ecran complet", ToggleFullScreen)],
        },
    ]);
}

fn toggle_fullscreen(cx: &mut App) {
    if let Some(window) = cx.active_window() {
        let _ = window.update(cx, |_, window, _| window.toggle_fullscreen());
    }
}
