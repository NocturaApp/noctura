//! „Sursele tale”: câte un rând pentru fiecare sursă sau add-on, cu pătratul
//! colorat cu inițiala, tipul, ce aduce și comutatorul care o pornește sau o
//! oprește; cele adăugate de om au și „Elimină”. Sursa stricată nu are
//! comutator, ci „Vezi eroarea”, care explică ce e greșit, ca omul să știe ce
//! să repare.

use gpui::{Context, Div, FontWeight, ParentElement, Styled, Window, div, px, rgb};

use crate::anim::fade_up;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::prefs::Source;
use crate::settings_parts::{AMBER, LINE, NOTE, heading, warning};
use crate::settings_source_parts::{control, initial, remove_button};
use crate::settings_subsro::key_panel;
use crate::subsro;
use crate::theme::{SURFACE, TEXT_MUTED};

pub fn source_list(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let mut list = div()
        .flex()
        .flex_col()
        .rounded(px(14.))
        .bg(rgb(SURFACE))
        .overflow_hidden();
    for (index, source) in noctura.prefs.sources.iter().enumerate() {
        // Fiecare rând are animația lui, deci o sursă abia adăugată apare animat.
        let mut row = source_row(index, source, noctura.settings.error_open, cx);
        // Subs.ro are nevoie de cheia omului; locul ei e chiar sub rând.
        if source.name == subsro::NAME && source.enabled {
            row = row.child(key_panel(noctura, window, cx));
        }
        list = list.child(fade_up(("settings-source", index), 8., row));
    }
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(heading("Sursele tale"))
        .child(list)
}

fn source_row(index: usize, source: &Source, error_open: bool, cx: &mut Context<Noctura>) -> Div {
    let about_color = match source.broken {
        Some(_) => AMBER,
        None => TEXT_MUTED,
    };
    let title = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::BOLD)
                .child(tr(source.name)),
        )
        .child(
            div()
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(NOTE))
                .child(tr(source.kind)),
        );
    let words = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(title)
        .child(
            div()
                .text_size(px(14.))
                .text_color(rgb(about_color))
                // Unele add-on-uri (Torrentio) au o descriere cât un paragraf.
                .line_clamp(2)
                .text_ellipsis()
                .child(tr(source.about)),
        );
    let line = div()
        .flex()
        .items_center()
        .gap(px(16.))
        .child(initial(source))
        .child(words);
    let line = match source.link.is_empty() {
        true => line,
        false => line.child(remove_button(index, cx)),
    };
    let line = line.child(control(index, source, error_open, cx));
    let row = div()
        .px(px(20.))
        .py(px(16.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .border_b_1()
        .border_color(rgb(LINE))
        .child(line);
    match source.broken {
        Some(error) if error_open => row.child(fade_up(
            ("settings-source-error", index),
            6.,
            warning(error),
        )),
        _ => row,
    }
}
