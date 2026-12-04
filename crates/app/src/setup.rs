//! Configurarea de la prima pornire: opt pași (bun venit, protecția IP,
//! stocare, surse, ce-ți place, cine se uită, calitatea, gata) peste o imagine de film estompată. Alegerile intră
//! direct în `noctura.prefs`, aceleași pe care le schimbă apoi ecranul Setări.

use std::fs;
use std::path::PathBuf;

use gpui::{
    AnyElement, App, Context, Div, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    Window, div, px,
};

use crate::anim::slide_in;
use crate::discover_fetch::FoundRow;
use crate::focus_scroll::scroll_area;
use crate::noctura::Noctura;
use crate::setup_backdrop::backdrop;
use crate::setup_nav::{footer, top_bar};

/// Câți pași are configurarea.
pub const STEPS: usize = 8;

pub struct SetupState {
    pub step: usize,
    /// Pasul de dinainte: de acolo vine imaginea care se estompează și direcția alunecării.
    pub from: usize,
    /// Crește la fiecare schimbare de pas, ca animațiile să pornească din nou.
    pub turn: usize,
    /// Lista limbilor de pe primul pas e deschisă.
    pub languages_open: bool,
    /// Filmele populare din genurile alese la „Ce-ți place?”, aduse de la Cinemeta.
    pub genre_rows: Vec<FoundRow>,
}

impl SetupState {
    pub fn new(_cx: &mut App) -> Self {
        SetupState {
            step: 0,
            from: 0,
            turn: 0,
            languages_open: false,
            genre_rows: Vec::new(),
        }
    }
}

/// Fișierul gol care spune că configurarea s-a făcut o dată.
fn marker() -> Option<PathBuf> {
    let dir = dirs::data_dir()?;
    Some(dir.join("Noctura").join("setup-done"))
}

pub fn setup_done() -> bool {
    match marker() {
        Some(path) => path.exists(),
        None => false,
    }
}

/// Scrie semnul „gata”. O eroare aici nu e gravă: în cel mai rău caz
/// configurarea apare din nou la pornirea următoare.
pub fn mark_done() {
    let Some(path) = marker() else {
        return;
    };
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let _ = fs::write(&path, "1");
}

pub fn setup_screen(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let state = &noctura.setup;
    // Înainte, pasul nou vine din dreapta; înapoi, din stânga.
    let from = match state.step >= state.from {
        true => 80.,
        false => -80.,
    };
    let content = slide_in(
        ("setup-step", state.turn),
        from,
        div().w_full().child(step_content(noctura, window, cx)),
    );
    // Pasul stă la mijloc pe verticală prin margini automate, nu `justify_center`:
    // când pasul e mai înalt decât fereastra, marginile devin 0 și derularea
    // începe de sus, în loc să taie titlul pe deasupra.
    let centered = div()
        .min_h_full()
        .flex()
        .flex_col()
        .child(div().my_auto().flex_none().w_full().child(content));
    let body = scroll_area("setup-body")
        .flex_1()
        .min_h(px(0.))
        .overflow_y_scroll()
        .px(px(crate::layout::side() * 2.))
        .py(px(12.))
        .child(centered);

    div()
        .relative()
        .size_full()
        .overflow_hidden()
        .child(backdrop(state))
        .child(
            div()
                .absolute()
                .size_full()
                .flex()
                .flex_col()
                .child(top_bar(state, window))
                .child(body)
                .child(footer(state, cx)),
        )
}

fn step_content(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> AnyElement {
    match noctura.setup.step {
        0 => crate::setup_welcome::welcome(noctura, window, cx).into_any_element(),
        1 => crate::setup_network::network(noctura, window, cx).into_any_element(),
        2 => crate::setup_storage::storage(noctura, window, cx).into_any_element(),
        3 => crate::setup_sources::sources(noctura, window, cx).into_any_element(),
        4 => crate::setup_taste::taste_step(noctura, cx).into_any_element(),
        5 => crate::setup_viewers::viewers_step(noctura, window, cx).into_any_element(),
        6 => crate::setup_quality::quality_step(noctura, cx).into_any_element(),
        _ => crate::setup_summary::summary(noctura).into_any_element(),
    }
}
