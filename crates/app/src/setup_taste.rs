//! Pasul „Ce-ți place?” din configurare: genurile, epocile și câteva filme
//! preferate. Fără el, recomandările ar porni de la zero și ar avea nevoie de
//! câteva filme văzute până să spună ceva; așa, Acasă e personală din prima zi.
//! Alegerile intră în `Taste` (genurile și epocile direct, filmele ca „îmi place”)
//! și se pot face oricând din nou, din „Refă configurarea”.

use gpui::{ClickEvent, Context, Div, ParentElement, Styled, div, px};

use crate::chip::chip;
use crate::focus_press::OnPress;
use crate::genre_names::GENRES;
use crate::lang::{Lang, current, tr};
use crate::noctura::Noctura;
use crate::setup_heading::step_heading;
use crate::setup_parts::field_label;
use crate::setup_taste_films::favorite_films;

/// Al câtelea pas e acesta; `setup_nav.rs` pregătește filmele când ajungi aici.
pub const TASTE_STEP: usize = 4;

/// Epocile de ales și deceniile pe care le aduc în profil (cheile `y:`).
pub const ERAS: [(&str, &[u32]); 7] = [
    ("Clasice", &[1930, 1940, 1950, 1960]),
    ("'70", &[1970]),
    ("'80", &[1980]),
    ("'90", &[1990]),
    ("2000", &[2000]),
    ("2010", &[2010]),
    ("2020", &[2020]),
];

/// Cât de lat e pasul. Rândurile de etichete îl primesc și ele: GPUI le măsoară
/// înălțimea pe toată lățimea ferestrei, nu pe a pasului, și ar ieși cu un rând
/// mai puțin decât se desenează, iar „Epoci” ar ajunge peste ultimul rând.
const WIDTH: f32 = 900.;

pub fn taste_step(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    div()
        .w_full()
        .max_w(px(WIDTH))
        .flex()
        .flex_col()
        .gap(px(22.))
        .child(step_heading(
            TASTE_STEP,
            "Ce-ți place?",
            "Alege câteva genuri și filme. Recomandările pornesc de aici și învață apoi din ce vezi.",
        ))
        .child(field_label("Genuri"))
        .child(genre_chips(noctura, cx))
        .child(field_label("Epoci"))
        .child(era_chips(noctura, cx))
        .child(field_label("Filme care ți-au plăcut"))
        .child(favorite_films(noctura, cx))
}

fn genre_chips(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    let mut row = chip_row();
    for (index, (name, ro, en)) in GENRES.iter().enumerate() {
        let label = match current() {
            Lang::Ro => *ro,
            Lang::En => *en,
        };
        let on = noctura.taste.genres.iter().any(|genre| genre == name);
        let pick =
            cx.listener(move |noctura, _: &ClickEvent, _, cx| noctura.toggle_genre(name, cx));
        row = row.child(chip(("setup-genre", index), label, on).on_press(pick));
    }
    row
}

fn era_chips(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    let mut row = chip_row();
    for (index, (name, decades)) in ERAS.iter().enumerate() {
        let label = match *name {
            "Clasice" => tr("Clasice").to_string(),
            _ => tr("Anii {}").replace("{}", name),
        };
        let on = noctura.taste.eras.contains(&decades[0]);
        let pick = cx.listener(move |noctura, _: &ClickEvent, _, cx| noctura.toggle_era(index, cx));
        row = row.child(chip(("setup-era", index), label, on).on_press(pick));
    }
    row
}

fn chip_row() -> Div {
    div().w_full().max_w(px(WIDTH)).flex().flex_wrap().gap(px(10.))
}
