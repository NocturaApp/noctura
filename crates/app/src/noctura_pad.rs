//! Gamepad-ul în aplicație. Pe ecranele obișnuite face ce fac săgețile, Enter
//! și Backspace; în player are comenzile lui: A sau Start pauză, ←/→ ±10 s,
//! ↑/↓ volumul, B înapoi.

use futures::StreamExt;
use gpui::{Context, Window};

use crate::focus_move::{press, step};
use crate::focus_pick::Dir;
use crate::gamepad::{self, Pad};
use crate::noctura::{Noctura, Screen};

impl Noctura {
    /// Apăsările vin din firul gamepad-ului; aici, pe firul principal, le aplicăm.
    /// Bucla se termină singură când firul se oprește (de pildă fără gamepad).
    pub fn listen_to_gamepad(window: &Window, cx: &mut Context<Self>) {
        let mut pads = gamepad::start();
        cx.spawn_in(window, async move |noctura, cx| {
            while let Some(pad) = pads.next().await {
                let done =
                    noctura.update_in(cx, |noctura, window, cx| noctura.on_pad(pad, window, cx));
                if done.is_err() {
                    return;
                }
            }
        })
        .detach();
    }

    fn on_pad(&mut self, pad: Pad, window: &mut Window, cx: &mut Context<Self>) {
        if self.screen == Screen::Player {
            return self.pad_in_player(pad, window, cx);
        }
        let lightbox = self.photos.open.is_some();
        match pad {
            Pad::Up => step(Dir::Up, window),
            Pad::Down => step(Dir::Down, window),
            // În vizualizatorul de poze, stânga și dreapta schimbă poza, ca săgețile.
            Pad::Left if lightbox => self.photo_step(false, cx),
            Pad::Right if lightbox => self.photo_step(true, cx),
            Pad::Left => step(Dir::Left, window),
            Pad::Right => step(Dir::Right, window),
            Pad::Accept => press(window, cx),
            Pad::Back => self.go_back(window, cx),
            // Start pornește și oprește filmul; în afara playerului nu face nimic.
            Pad::Start => {}
        }
        cx.notify();
    }

    fn pad_in_player(&mut self, pad: Pad, window: &mut Window, cx: &mut Context<Self>) {
        if pad == Pad::Back {
            return self.leave_player(window, cx);
        }
        let Some(player) = &mut self.player else {
            return;
        };
        player.wake();
        match pad {
            Pad::Accept | Pad::Start => player.toggle_play(),
            Pad::Left => player.skip(-10.),
            Pad::Right => player.skip(10.),
            Pad::Up => player.change_volume(0.1),
            Pad::Down => player.change_volume(-0.1),
            Pad::Back => {}
        }
        cx.notify();
    }
}
