//! Butoanele din fereastra de detalii: „Redă”, „Lista mea” (+ / ✓) și
//! „Păstrează pe disc”, care oprește ștergerea automată din cache.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Styled, div, px, rgb,
};

use crate::anim::slide_in;
use crate::details::DetailsState;
use crate::details_toggle::round_toggle;
use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::lang::tr;
use crate::swell::Swell;
use crate::theme::{ACCENT, BG, TEXT, TEXT_MUTED};

pub fn buttons(state: &DetailsState, cx: &mut Context<Swell>) -> Div {
    let play_label = match state.details.watched {
        Some(watched) => tr("Redă de la {}").replace("{}", &watched.position_clock()),
        None => tr("Redă").to_string(),
    };
    let name = state.details.name;
    let art = state.details.art;
    let play = div()
        .id("details-play")
        .flex()
        .items_center()
        .gap(px(12.))
        .h(px(52.))
        .pl(px(22.))
        .pr(px(28.))
        .rounded(px(8.))
        .bg(rgb(TEXT))
        .text_color(rgb(BG))
        .text_size(px(17.))
        .font_weight(FontWeight::BOLD)
        .cursor_pointer()
        .on_press(
            cx.listener(move |swell, _: &ClickEvent, window, cx| swell.play(name, art, window, cx)),
        )
        .child(icon("play", 24., BG))
        .child(play_label);

    let list_icon = match state.in_list {
        true => "check",
        false => "plus",
    };
    let list = round_toggle("toggle-list", list_icon, TEXT, false, state.list_turn)
        .on_press(cx.listener(|swell, _: &ClickEvent, _, cx| swell.toggle_in_list(cx)));

    let keep_color = match state.keep {
        true => ACCENT,
        false => TEXT,
    };
    let keep = round_toggle(
        "toggle-keep",
        "download",
        keep_color,
        state.keep,
        state.keep_turn,
    )
    .on_press(cx.listener(|swell, _: &ClickEvent, _, cx| {
        swell.change_details(
            |s| {
                s.keep = !s.keep;
                s.keep_turn += 1;
            },
            cx,
        )
    }));

    let mut row = div()
        .flex()
        .items_center()
        .gap(px(12.))
        .child(play)
        .child(list)
        .child(keep);
    if state.keep {
        // Explicația alunecă din stânga, dinspre buton, în loc să apară brusc.
        let note = div()
            .text_size(px(14.))
            .text_color(rgb(TEXT_MUTED))
            .child(tr("Păstrat pe disc, nu se șterge automat"));
        row = row.child(slide_in(("keep-note", state.keep_turn), -16., note));
    }
    row
}
