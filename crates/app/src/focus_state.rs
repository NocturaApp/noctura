//! Unde e focusul de la tastatură și gamepad. Îl ținem ca un punct pe ecran
//! (centrul țintei), nu ca un buton anume: butoanele se refac la fiecare
//! desenare, iar la fiecare desenare îl regăsim pe cel mai apropiat de punct.
//! Starea stă în modul, ca lista din `focus_nav.rs`: o citesc și tastele, și
//! inelul desenat (`focus_ring.rs`), care nu are acces la `Noctura`.
//!
//! Când se deschide un strat (detalii, meniu, vizualizatorul de poze), punctul
//! de dedesubt se păstrează, iar la închidere focusul revine acolo, pe butonul
//! care l-a deschis, ca pe un televizor.

use std::cell::{Cell, RefCell};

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
    /// Punctul cu focus de sub fiecare strat deschis, cel de jos primul.
    static UNDER: RefCell<Vec<Option<Point<Pixels>>>> = const { RefCell::new(Vec::new()) };
}

/// O copie a stării; după schimbări se pune înapoi cu `set_nav`.
pub fn nav() -> Nav {
    NAV.get()
}

pub fn set_nav(nav: Nav) {
    NAV.set(nav);
}

/// Chemată la fiecare desenare cu numărul de straturi deschise. Un strat nou
/// păstrează punctul de acum; unul închis îl dă înapoi. Dacă se închid mai
/// multe deodată, câștigă cel de jos, adică butonul de pe ecranul de bază.
pub fn follow_layers(layers: usize) {
    let mut state = nav();
    UNDER.with_borrow_mut(|under| {
        while under.len() < layers {
            under.push(state.at);
        }
        while under.len() > layers {
            if let Some(Some(at)) = under.pop() {
                state.at = Some(at);
            }
        }
    });
    set_nav(state);
}
