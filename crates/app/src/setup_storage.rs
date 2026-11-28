//! Pasul „Stocare”: ce se întâmplă cu filmele văzute, limita de spațiu, folderul
//! unde stau și seed-ul. Valorile implicite din PLAN.md (20 GB, seed activ) sunt
//! deja alese, deci utilizatorul poate trece mai departe fără să schimbe nimic.

use gpui::{ClickEvent, Context, Div, InteractiveElement, ParentElement, Styled, Window, div, px};

use crate::anim::fade_up;
use crate::focus_press::OnPress;
use crate::prefs::CacheMode;
use crate::setup_heading::step_heading;
use crate::setup_limit::limit_row;
use crate::setup_parts::{field_label, option_card, switch_row};
use crate::swell::Swell;
use crate::text_input::text_field;

const CACHES: [(CacheMode, &str, &str); 3] = [
    (
        CacheMode::AfterWatch,
        "Șterge după ce văd",
        "Nu ocupă spațiu deloc.",
    ),
    (
        CacheMode::Limit,
        "Păstrează până la o limită",
        "Cele mai vechi pleacă primele.",
    ),
    (
        CacheMode::KeepAll,
        "Păstrează tot",
        "Nimic nu se șterge automat.",
    ),
];

pub fn storage(swell: &Swell, window: &Window, cx: &mut Context<Swell>) -> Div {
    let mut list = div().flex().flex_col().gap(px(10.));
    for (i, (mode, label, about)) in CACHES.into_iter().enumerate() {
        let on = swell.prefs.cache == mode;
        let pick = cx.listener(move |swell, _: &ClickEvent, _, cx| {
            swell.prefs.cache = mode;
            cx.notify();
        });
        list = list.child(
            option_card(on, label, "", about)
                .id(("setup-cache", i))
                .on_press(pick),
        );
    }
    // Limita are sens doar pentru opțiunea din mijloc.
    if swell.prefs.cache == CacheMode::Limit {
        list = list.child(fade_up(
            "setup-limit",
            8.,
            limit_row(swell.prefs.cache_limit, cx),
        ));
    }

    let folder = text_field(
        "setup-folder",
        &swell.prefs.cache_folder,
        "~/Movies/Swell",
        |s| &mut s.prefs.cache_folder,
        window,
        cx,
    );
    let flip_seed = cx.listener(|swell, _: &ClickEvent, _, cx| {
        swell.prefs.seed = !swell.prefs.seed;
        cx.notify();
    });
    let seed = switch_row(
        swell.prefs.seed,
        "Ajută și pe alții după ce termini",
        "Până trimiți cât ai primit, cel mult o oră, doar cât e aplicația deschisă.",
    )
    .id("setup-seed")
    .on_press(flip_seed);

    div()
        .max_w(px(640.))
        .flex()
        .flex_col()
        .gap(px(20.))
        .child(step_heading(
            2,
            "Stocare",
            "Filmele se descarcă pe disc cât le vezi. Alege cât spațiu le dai.",
        ))
        .child(list)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(10.))
                .child(field_label("Folderul pentru filme"))
                .child(folder),
        )
        .child(seed)
}
