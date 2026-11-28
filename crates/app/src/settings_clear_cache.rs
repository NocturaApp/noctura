//! Butonul „Golește cache-ul” de pe fila „Stocare”. Ștergerea nu se poate anula,
//! așa că întâi întrebăm, cu fereastra sistemului. Rămân filmele marcate
//! „Păstrează pe disc” și cel care rulează acum; istoricul nu se atinge, iar un
//! film șters se descarcă din nou la Play.

use gpui::{ClickEvent, Context, Div, PromptLevel, Stateful, Window};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::settings_parts::outline_button;

pub fn clear_cache_button(cx: &mut Context<Noctura>) -> Stateful<Div> {
    outline_button("settings-clear-cache", "Golește cache-ul", 40.)
        .on_press(cx.listener(|_, _: &ClickEvent, window, cx| ask_first(window, cx)))
}

fn ask_first(window: &mut Window, cx: &mut Context<Noctura>) {
    let answers = [tr("Golește"), tr("Renunță")];
    let answer = window.prompt(
        PromptLevel::Warning,
        tr("Golești cache-ul?"),
        Some(tr(
            "Se șterg filmele descărcate, în afară de cele marcate „Păstrează pe disc”. Istoricul rămâne, iar la Play un film se descarcă din nou.",
        )),
        &answers,
        cx,
    );
    cx.spawn(async move |noctura, cx| {
        // Primul buton e „Golește”; orice altceva (și Escape) lasă totul cum e.
        if answer.await == Ok(0) {
            let _ = noctura.update(cx, |noctura, cx| noctura.clear_cache_now(cx));
        }
    })
    .detach();
}
