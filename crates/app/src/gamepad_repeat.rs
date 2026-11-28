//! Repetarea direcțiilor ținute pe gamepad, ca la o tastă ținută apăsat: o
//! apăsare scurtă mută focusul o dată, una lungă îl mută mai departe singură.
//! Firul gamepad-ului (`gamepad.rs`) doarme până la repetarea următoare.

use std::time::{Duration, Instant};

use crate::gamepad_map::Pad;

/// Prima repetare vine mai târziu, ca o apăsare scurtă să mute o singură dată.
const FIRST_REPEAT: Duration = Duration::from_millis(350);
const REPEAT: Duration = Duration::from_millis(180);

/// Direcția ținută acum și când trebuie repetată.
pub struct Repeat {
    held: Option<Pad>,
    next_at: Instant,
}

impl Repeat {
    pub fn new() -> Self {
        Repeat {
            held: None,
            next_at: Instant::now(),
        }
    }

    /// Doar direcțiile se repetă; A, B și Start ținute apăsat nu fac nimic în plus.
    pub fn press(&mut self, pad: Pad) {
        match pad {
            Pad::Up | Pad::Down | Pad::Left | Pad::Right => {
                self.held = Some(pad);
                self.next_at = Instant::now() + FIRST_REPEAT;
            }
            Pad::Accept | Pad::Back | Pad::Start => {}
        }
    }

    pub fn release(&mut self, pad: Pad) {
        if self.held == Some(pad) {
            self.held = None;
        }
    }

    /// Direcția ținută, dacă i-a venit vremea să se repete.
    pub fn due(&mut self) -> Option<Pad> {
        let pad = self.held?;
        if Instant::now() < self.next_at {
            return None;
        }
        self.next_at = Instant::now() + REPEAT;
        Some(pad)
    }

    /// Cât poate aștepta firul un eveniment nou: până la repetare, sau oricât.
    pub fn wait(&self) -> Option<Duration> {
        self.held?;
        Some(self.next_at.saturating_duration_since(Instant::now()))
    }
}
