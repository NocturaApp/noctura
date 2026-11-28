//! Partea de jos a ferestrei serialului: descrierea, nota despre torrentul comun
//! al capitolelor, alegerea sezonului și lista de episoade a sezonului ales.

use gpui::{ClickEvent, Context, Div, FontWeight, ParentElement, Styled, div, px, relative, rgb};

use crate::chip::chip;
use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::lang::tr;
use crate::layout;
use crate::noctura::Noctura;
use crate::series::SeriesState;
use crate::series_chapters::{TEXT_FAINT, episode_list};
use crate::series_show::Show;
use crate::series_words::season_name;
use crate::theme::{SAFE, TEXT_ON_ART};

pub fn body(state: &SeriesState, cx: &mut Context<Noctura>) -> Div {
    let el = div()
        .pt(px(8.))
        .px(px(layout::side()))
        .pb(px(40.))
        .flex()
        .flex_col()
        .gap(px(24.));
    let Some(show) = &state.show else {
        return el;
    };
    let mut el = el;
    if let Some(meta) = &show.meta
        && !meta.about.is_empty()
    {
        el = el.child(
            div()
                .text_size(px(16.))
                .line_height(relative(1.6))
                .text_color(rgb(TEXT_ON_ART))
                .child(meta.about.clone()),
        );
    }
    if show.chapters() {
        el = el.child(pack_note(show.episodes().len()));
    }
    el = el.child(heading(show, state.season, cx));
    match (show.loaded, show.episodes().is_empty()) {
        (false, _) => el.child(faint(tr("Se citesc episoadele…"))),
        (true, true) => el.child(faint(tr("Nu am găsit episoadele acestui serial."))),
        (true, false) => el.child(episode_list(show, state.season, cx)),
    }
}

fn faint(text: &str) -> Div {
    div()
        .text_size(px(14.))
        .text_color(rgb(TEXT_FAINT))
        .child(text.to_string())
}

fn pack_note(chapters: usize) -> Div {
    let text = tr(
        "Toate cele {} capitole sunt într-un singur torrent. Descărcăm doar capitolul \
         pe care îl vezi și începutul celui următor, ca să treci direct mai departe.",
    )
    .replace("{}", &chapters.to_string());
    div()
        .flex()
        .gap(px(12.))
        .px(px(16.))
        .py(px(14.))
        .rounded(px(10.))
        .bg(rgb(0x0E2228))
        .text_size(px(14.))
        .line_height(relative(1.5))
        .text_color(rgb(0xB5EDE7))
        .child(div().mt(px(1.)).child(icon("check", 20., SAFE)))
        .child(div().flex_1().min_w(px(0.)).child(text))
}

/// Sezoanele sunt pastile, ca toate să se vadă deodată; cu un singur sezon lipsesc.
fn heading(show: &Show, current: u32, cx: &mut Context<Noctura>) -> Div {
    let title = match show.chapters() {
        true => tr("Capitole"),
        false => tr("Episoade"),
    };
    let mut el = div().flex().flex_col().gap(px(14.)).child(
        div()
            .text_size(px(22.))
            .font_weight(FontWeight::BOLD)
            .child(title),
    );
    let seasons = show.seasons();
    if seasons.len() < 2 {
        return el;
    }
    let mut row = div().flex().flex_wrap().gap(px(10.));
    for season in seasons {
        let pick = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
            noctura.series.season = season;
            cx.notify();
        });
        let label = season_name(season);
        row = row.child(
            chip(("series-season", season as usize), label, season == current).on_press(pick),
        );
    }
    el = el.child(row);
    el
}
