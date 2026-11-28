//! Tastatura pe ecranele obișnuite: săgețile mută focusul, Enter și Space apasă
//! butonul cu focus, Backspace duce înapoi. Tastele le primim cu
//! `observe_keystrokes`, nu pe un `div`: așa ajung la noi oricine ar avea focusul,
//! chiar și când nu-l are nimeni (atunci GPUI le dă doar rădăcinii ferestrei).

use gpui::{Context, Keystroke, Window};

use crate::focus_move::{press, step};
use crate::focus_nav;
use crate::focus_pick::Dir;
use crate::noctura::{Noctura, Screen};

impl Noctura {
    pub fn listen_to_keys(cx: &mut Context<Self>) {
        cx.observe_keystrokes(|noctura, event, window, cx| {
            noctura.nav_key(&event.keystroke, window, cx)
        })
        .detach();
    }

    fn nav_key(&mut self, key: &Keystroke, window: &mut Window, cx: &mut Context<Self>) {
        // Playerul și câmpurile de text au tastele lor, iar scurtăturile cu
        // Cmd, Ctrl sau Alt sunt ale meniurilor.
        let held = key.modifiers;
        if self.screen == Screen::Player || focus_nav::typing() {
            return;
        }
        if held.platform || held.control || held.alt {
            return;
        }
        // Vizualizatorul de poze schimbă poza cu ←/→ (vezi `photos_lightbox.rs`).
        let lightbox = self.photos.open.is_some();
        match key.key.as_str() {
            "up" => step(Dir::Up, window),
            "down" => step(Dir::Down, window),
            "left" if !lightbox => step(Dir::Left, window),
            "right" if !lightbox => step(Dir::Right, window),
            "enter" | "space" => press(window, cx),
            "backspace" => self.go_back(window, cx),
            _ => {}
        }
    }

    /// Backspace și butonul B: închide ce e deschis deasupra, altfel iese din
    /// player sau duce pe Acasă. Escape rămâne cum era (vezi `details.rs`).
    pub fn go_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.menu.is_some() {
            return self.close_menu(cx);
        }
        if self.details.is_some() {
            return self.close_details(cx);
        }
        if self.series.open == Some(self.visit) {
            return self.close_series(cx);
        }
        if self.photos.open.is_some() {
            self.photos.open = None;
            cx.notify();
            return;
        }
        match self.screen {
            Screen::Player => self.leave_player(window, cx),
            // Pe Acasă nu mai e nimic în spate; configurarea are butonul ei „Înapoi”.
            Screen::Home | Screen::Setup => {}
            _ => self.go(Screen::Home, window, cx),
        }
    }
}
