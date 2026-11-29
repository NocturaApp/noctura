//! Outro-ul de după ultimul episod al unui serial (starea e în `finale.rs`):
//! „Ai terminat serialul”, titlul, întrebarea „Ți-a plăcut?” cu 👍 / 👎 și
//! două butoane, „Înapoi” și, cât încă rulează genericul, „Vezi genericul”.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, div, px, rgb, rgba,
};

use crate::details_toggle::round_toggle;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::player::PlayerState;
use crate::player_next::card_button;
use crate::series_chapters::TEXT_FAINT;
use crate::theme::{ACCENT, TEXT, TEXT_MUTED};
use crate::thumb::Thumb;
use crate::tmdb_titles::card_title;

pub fn finale_card(state: &PlayerState, cx: &mut Context<Noctura>) -> Div {
    let layer = div().absolute().size_full();
    if !state.finale_shown() {
        return layer;
    }
    let name = card_title(&state.item.id, &state.item.name);
    let mut panel = div()
        .id("finale")
        .occlude()
        .w(px(520.))
        .p(px(32.))
        .rounded(px(16.))
        .bg(rgba(0x111626F2))
        .flex()
        .flex_col()
        .items_center()
        .text_center()
        .child(
            div()
                .text_size(px(13.))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(ACCENT))
                .child(tr("Ai terminat serialul").to_uppercase()),
        )
        .child(
            div()
                .mt(px(8.))
                .text_size(px(30.))
                .font_weight(FontWeight::BOLD)
                .child(name),
        )
        .child(
            div()
                .mt(px(20.))
                .text_size(px(17.))
                .text_color(rgb(TEXT_MUTED))
                .child(tr("Ți-a plăcut?")),
        )
        .child(choices(state, cx));
    if state.finale.thumb != Thumb::None {
        let thanks = tr("Mulțumim! Recomandările țin cont de asta.");
        panel = panel.child(
            div()
                .mt(px(14.))
                .text_size(px(14.))
                .text_color(rgb(TEXT_FAINT))
                .child(thanks),
        );
    }
    // Peste filmul oprit, întunecat, ca restul să treacă în plan secund.
    layer
        .flex()
        .items_center()
        .justify_center()
        .bg(rgba(0x000000A6))
        .child(panel.child(buttons(state, cx)))
}

/// 👍 „Mi-a plăcut” și 👎 „Nu e pentru mine”, cu numele sub buton.
fn choices(state: &PlayerState, cx: &mut Context<Noctura>) -> Div {
    let finale = &state.finale;
    let up_on = finale.thumb == Thumb::Up;
    let down_on = finale.thumb == Thumb::Down;
    let up = round_toggle("finale-up", "thumb-up", color(up_on), up_on, finale.up_turn)
        .on_press(cx.listener(|noctura, _: &ClickEvent, _, cx| noctura.rate_finale(Thumb::Up, cx)));
    let down = round_toggle(
        "finale-down",
        "thumb-down",
        color(down_on),
        down_on,
        finale.down_turn,
    )
    .on_press(cx.listener(|noctura, _: &ClickEvent, _, cx| noctura.rate_finale(Thumb::Down, cx)));
    div()
        .mt(px(16.))
        .flex()
        .gap(px(40.))
        .child(choice(up, "Mi-a plăcut"))
        .child(choice(down, "Nu e pentru mine"))
}

fn choice(button: Stateful<Div>, label: &'static str) -> Div {
    let label = div()
        .mt(px(8.))
        .text_size(px(14.))
        .text_color(rgb(TEXT_MUTED))
        .child(tr(label));
    div()
        .flex()
        .flex_col()
        .items_center()
        .child(button)
        .child(label)
}

/// „Vezi genericul” doar cât mai e ceva de văzut; la final rămâne „Înapoi”.
fn buttons(state: &PlayerState, cx: &mut Context<Noctura>) -> Div {
    let back = cx.listener(|noctura, _: &ClickEvent, window, cx| noctura.leave_player(window, cx));
    let mut row = div()
        .mt(px(26.))
        .flex()
        .gap(px(10.))
        .child(card_button("finale-back", "Înapoi", true).on_click(back));
    if !state.at_end() {
        let credits = cx.listener(|noctura, _: &ClickEvent, _, cx| noctura.watch_credits(cx));
        row = row.child(card_button("finale-credits", "Vezi genericul", false).on_click(credits));
    }
    row
}

fn color(on: bool) -> u32 {
    match on {
        true => ACCENT,
        false => TEXT,
    }
}
