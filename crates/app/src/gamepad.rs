//! Gamepad-ul, prin `gilrs`. Un fir separat așteaptă apăsările (gilrs se citește
//! blocant) și le trimite aplicației ca `Pad`, pe un canal. Dacă nu se poate
//! citi niciun gamepad (sistem nesuportat, fără permisiune), firul se oprește în
//! liniște, canalul se închide și aplicația merge doar cu tastatura și mouse-ul.

use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use gilrs::Gilrs;

use crate::gamepad_map::{Sticks, read};
use crate::gamepad_repeat::Repeat;

pub use crate::gamepad_map::Pad;

/// Pornește firul gamepad-ului; apăsările vin pe canalul întors.
pub fn start() -> UnboundedReceiver<Pad> {
    let (sender, receiver) = unbounded();
    let thread = std::thread::Builder::new().name("gamepad".into());
    // Dacă firul nu pornește, canalul se închide singur: fără gamepad, nimic altceva.
    let _ = thread.spawn(move || run(sender));
    receiver
}

fn run(sender: UnboundedSender<Pad>) {
    let Ok(mut gilrs) = Gilrs::new() else {
        return;
    };
    let mut sticks = Sticks::default();
    let mut repeat = Repeat::new();
    loop {
        // Fără nimic ținut apăsat, firul doarme până la evenimentul următor.
        let mut pad = None;
        if let Some(event) = gilrs.next_event_blocking(repeat.wait()) {
            pad = read(event.event, &mut sticks, &mut repeat);
        }
        if pad.is_none() {
            pad = repeat.due();
        }
        let Some(pad) = pad else {
            continue;
        };
        // Aplicația s-a închis: nu mai are cine să asculte.
        if sender.unbounded_send(pad).is_err() {
            return;
        }
    }
}
