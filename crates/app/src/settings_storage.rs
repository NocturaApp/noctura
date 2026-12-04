//! Fila „Stocare și seed” (PLAN.md, secțiunile 6 și 7): ce se întâmplă cu
//! filmele după ce le vezi, cât spațiu au voie să ocupe, în ce folder stau și
//! dacă le dai mai departe altora după ce termini. Jos, canalul de actualizări:
//! doar versiunile stabile sau și cele de test (`update_channel.rs`).

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled,
    Window, div, px, rgb,
};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::prefs::CacheMode;
use crate::settings_folder::folder;
use crate::settings_parts::{LINE, heading};
use crate::settings_switch_row::switch_row;
use crate::settings_usage::usage;
use crate::theme::{ACCENT, SURFACE, TEXT_MUTED};

const MODES: [(CacheMode, &str, &str); 3] = [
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

pub fn storage_tab(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    // Grilă, nu rând flex: grila dă fiecărei coloane lățimea înainte să măsoare
    // textul, așa că un titlu rupt în două primește înălțimea potrivită.
    let mut cards = div().grid().grid_cols(3).gap(px(10.));
    for (index, (mode, label, about)) in MODES.iter().enumerate() {
        let on = noctura.prefs.cache == *mode;
        cards = cards.child(cache_card(index, *mode, label, about, on, cx));
    }
    let storage = div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(heading("Stocare"))
        .child(cards)
        .child(usage(noctura, cx))
        .child(folder(noctura, window, cx));
    let seed = switch_row(
        "settings-seed",
        "Ajută și pe alții după ce termini",
        "Până trimiți cât ai primit, cel mult o oră, doar cât e aplicația deschisă. În timpul filmului, trimiterea e limitată ca să nu te încetinească.",
        noctura.prefs.seed,
        |s, _| s.prefs.seed = !s.prefs.seed,
        cx,
    );
    let updates = switch_row(
        "settings-dev-updates",
        "Primește versiunile de test",
        "Noctura se actualizează la fiecare versiune de dezvoltare, nu doar la cele stabile. Vin mai des și pot avea greșeli.",
        noctura.prefs.dev_updates,
        |s, cx| s.flip_dev_updates(cx),
        cx,
    );
    div()
        .flex()
        .flex_col()
        .gap(px(28.))
        .child(storage)
        .child(section("Seed", seed))
        .child(section("Actualizări", updates))
}

fn section(title: &'static str, row: Stateful<Div>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(heading(title))
        .child(row)
}

fn cache_card(
    index: usize,
    mode: CacheMode,
    label: &'static str,
    about: &'static str,
    on: bool,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let pick = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
        noctura.prefs.cache = mode;
        cx.notify();
    });
    let ring = match on {
        true => ACCENT,
        false => LINE,
    };
    div()
        .id(("settings-cache", index))
        .p(px(18.))
        .flex()
        .flex_col()
        .gap(px(6.))
        .rounded(px(12.))
        .border_2()
        .border_color(rgb(ring))
        .bg(rgb(SURFACE))
        .cursor_pointer()
        .on_press(pick)
        .child(
            div()
                .text_size(px(15.))
                .font_weight(FontWeight::BOLD)
                .child(tr(label)),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(TEXT_MUTED))
                .child(tr(about)),
        )
}
