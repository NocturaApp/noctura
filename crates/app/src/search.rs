//! Ecranul Căutare: câmpul mare de sus, sugestiile de dedesubt și rezultatele.
//! Căutarea pornește singură la o scurtă pauză în scris (vezi `swell_search.rs`)
//! și întreabă toate sursele de filme din `indexers/`.

use gpui::{App, Context, Div, ParentElement, SharedString, Styled, Window, div, px};

use crate::anim::slide_in;
use crate::catalog::Card;
use crate::search_bar::search_bar;
use crate::search_hints::search_hints;
use crate::search_results::search_results;
use crate::swell::Swell;
use crate::text_input::TextField;

/// Unde a ajuns ultima căutare.
#[derive(Clone, Copy, PartialEq)]
pub enum SearchStatus {
    /// Câmpul e gol: nu s-a căutat nimic.
    Idle,
    Loading,
    Done,
    /// Nicio sursă n-a răspuns (fără internet, de exemplu).
    Failed,
}

pub struct SearchState {
    pub query: TextField,
    pub status: SearchStatus,
    /// Textul pentru care sunt `results`; poate rămâne în urma câmpului cât se caută.
    pub asked: String,
    pub results: Vec<Card>,
    /// Câte surse a întrebat ultima căutare și câte n-au răspuns.
    pub searched: usize,
    pub failed: usize,
    /// Crește la fiecare literă, ca o căutare veche să nu-și mai scrie rezultatele.
    pub turn: usize,
    /// Căutările sugerate sub câmp, din `indexers/home/rows.json`.
    pub hints: Vec<SharedString>,
}

impl SearchState {
    pub fn new(cx: &mut App) -> Self {
        SearchState {
            query: TextField::new(cx, ""),
            status: SearchStatus::Idle,
            asked: String::new(),
            results: Vec::new(),
            searched: 0,
            failed: 0,
            turn: 0,
            hints: Vec::new(),
        }
    }
}

pub fn search_screen(swell: &Swell, window: &Window, cx: &mut Context<Swell>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(28.))
        .child(search_bar(swell, window, cx))
        // Sugestiile vin din stânga, după câmp, ca privirea să coboare spre ele.
        .child(slide_in(
            ("search-hints", swell.visit),
            -24.,
            search_hints(swell, cx),
        ))
        .child(search_results(swell, cx))
}
