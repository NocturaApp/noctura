//! Meniul de subtitrări din player: butonul din rândul de comenzi deschide un
//! panou în dreapta cu limbile sosite și „Oprite” (și pistele audio, când sunt
//! mai multe). Înainte butonul trecea pe rând
//! prin limbi, iar ca să ajungi la a treia apăsai de trei ori fără să știi ce
//! urmează. Aspectul subtitrărilor se alege în Setări (`settings_subtitles.rs`).

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px, rgb, rgba,
};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::player::PlayerState;
use crate::player_audio_menu::audio_section;
use crate::player_buttons::button;
use crate::theme::{ACCENT, TEXT, TEXT_MUTED};

/// Coral cât timp se vede o subtitrare.
pub fn subs_button(state: &PlayerState, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let color = match state.subs.shown {
        Some(_) => ACCENT,
        None => TEXT,
    };
    let click = cx.listener(|noctura, _: &ClickEvent, _, cx| {
        if let Some(player) = &mut noctura.player {
            player.subs_menu = !player.subs_menu;
            player.stats = false;
            player.episodes = false;
            player.sources_menu = false;
            player.wake();
        }
        cx.notify();
    });
    let label = tr("Sunet și subtitrări (S)").to_string();
    button("player-subtitles", "player-subtitles", label, 30., color).on_click(click)
}

/// Stă unde stă și lista de episoade (`player_episodes.rs`); doar unul e deschis.
/// Limbile pot fi zeci, deci lista are o înălțime maximă și se derulează.
pub fn subs_panel(
    state: &PlayerState,
    window: &Window,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let height = (f32::from(window.viewport_size().height) - 260.).clamp(160., 440.);
    let panel = div()
        .id("player-subs-menu")
        .occlude()
        .absolute()
        .right(px(32.))
        .bottom(px(150.))
        .w(px(300.))
        .max_h(px(height))
        .overflow_y_scroll()
        .p(px(12.))
        .rounded(px(12.))
        .bg(rgba(0x111626F2))
        .flex()
        .flex_col()
        .gap(px(2.));
    // Pistele audio stau deasupra; fără mai multe piste, secțiunea lipsește.
    let mut panel = audio_section(panel, state, cx)
        .child(heading(tr("Subtitrări")))
        .child(row(None, tr("Oprite").to_string(), state, cx));
    for (index, track) in state.subs.tracks.iter().enumerate() {
        panel = panel.child(row(Some(index), track.label.clone(), state, cx));
    }
    if let Some(label) = &state.subs.loading {
        let text = tr("{} · se descarcă…").replace("{}", label);
        panel = panel.child(heading(&text));
    }
    for (index, offer) in state.subs.more.iter().enumerate() {
        panel = panel.child(more_row(index, offer.label.clone(), cx));
    }
    if state.subs.tracks.is_empty() && state.subs.more.is_empty() {
        panel = panel.child(heading(tr("Nu există subtitrări")));
    }
    panel
}

pub fn heading(text: &str) -> Div {
    div()
        .px(px(12.))
        .pt(px(10.))
        .pb(px(6.))
        .text_size(px(14.))
        .text_color(rgb(TEXT_MUTED))
        .child(text.to_string())
}

/// O limbă încă nedescărcată: click o descarcă și o arată (`noctura_subs_more.rs`).
fn more_row(index: usize, label: String, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let pick = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
        noctura.fetch_more_subtitle(index, cx);
        cx.notify();
    });
    line(("player-subs-more", index), label, TEXT).on_press(pick)
}

/// Limba care se vede e coral; click pe alta o arată pe aceea.
fn row(
    choice: Option<usize>,
    label: String,
    state: &PlayerState,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let color = match state.subs.shown == choice {
        true => ACCENT,
        false => TEXT,
    };
    let pick = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
        if let Some(player) = &mut noctura.player {
            player.choose_subtitle(choice);
            player.wake();
        }
        cx.notify();
    });
    let id = choice.map(|index| index + 1).unwrap_or(0);
    line(("player-subs-choice", id), label, color).on_press(pick)
}

/// Rândul unei limbi, la fel pentru cele descărcate, pentru cele de descărcat
/// și pentru pistele audio (`player_audio_menu.rs`).
pub fn line(id: (&'static str, usize), label: String, color: u32) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(12.))
        .py(px(10.))
        .rounded(px(8.))
        .text_size(px(15.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(color))
        .cursor_pointer()
        .hover(|s| s.bg(rgba(0xFFFFFF14)))
        .child(label)
}
