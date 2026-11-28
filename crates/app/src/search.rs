//! Ecranul Căutare: câmpul mare de sus, sugestiile de dedesubt și rezultatele,
//! filtrate pe loc la fiecare literă scrisă, după Search.dc.html.

use gpui::{App, Context, Div, ParentElement, Styled, Window, div, px};

use crate::anim::slide_in;
use crate::search_bar::search_bar;
use crate::search_hints::search_hints;
use crate::search_results::search_results;
use crate::swell::Swell;
use crate::text_input::TextField;

pub struct SearchState {
    pub query: TextField,
}

impl SearchState {
    pub fn new(cx: &mut App) -> Self {
        SearchState {
            query: TextField::new(cx, ""),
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
