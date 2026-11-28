//! Unde e focusul de la tastatură și gamepad. Îl ținem ca un punct pe ecran
//! (centrul țintei), nu ca un buton anume: butoanele se refac la fiecare
//! desenare, iar la fiecare desenare îl regăsim pe cel mai apropiat de punct.
//! Starea stă în modul, ca lista din `focus_nav.rs`: o citesc și tastele, și
//! inelul desenat (`focus_ring.rs`), care nu are acces la `Swell`.

use std::cell::Cell;

use gpui::{Pixels, Point};

#[derive(Clone, Copy)]
pub struct Nav {
    /// Centrul țintei cu focus; `None` până la prima tastă.
    pub at: Option<Point<Pixels>>,
    /// Inelul se vede: ultima mișcare a venit de la tastatură sau de la gamepad,
    /// nu de la mouse sau de la deget.
    pub shown: bool,
}

thread_local! {
    static NAV: Cell<Nav> = const { Cell::new(Nav { at: None, shown: false }) };
}

/// O copie a stării; după schimbări se pune înapoi cu `set_nav`.
pub fn nav() -> Nav {
    NAV.get()
}

pub fn set_nav(nav: Nav) {
    NAV.set(nav);
}
