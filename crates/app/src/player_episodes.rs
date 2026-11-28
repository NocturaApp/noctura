//! Lista episoadelor din player: butonul cu linii din rândul de comenzi deschide
//! un panou în dreapta cu toate episoadele serialului. Click pe unul îl pornește,
//! ca „Urmează” (`noctura_next_start.rs`), fără să mai ieși din player.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px, rgb, rgba,
};

use crate::episode_ref::EpisodeRef;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::player::PlayerState;
use crate::player_buttons::button;
use crate::series_next::is_current;
use crate::series_show::Show;
use crate::series_words::episode_name;
use crate::theme::{ACCENT, TEXT, TEXT_MUTED};

const WIDTH: f32 = 360.;

/// Coral cât timp panoul e deschis, ca butonul de detalii stream.
pub fn episodes_button(state: &PlayerState, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let color = match state.episodes {
        true => ACCENT,
        false => TEXT,
    };
    let click = cx.listener(|noctura, _: &ClickEvent, _, cx| {
        if let Some(player) = &mut noctura.player {
            player.episodes = !player.episodes;
            player.stats = false;
            player.subs_menu = false;
            player.sources_menu = false;
            player.wake();
        }
        cx.notify();
    });
    button(
        "player-episodes",
        "menu",
        tr("Episoade").to_string(),
        28.,
        color,
    )
    .on_click(click)
}

/// `show` e serialul din `series.show`; poate fi încă al altui titlu sau fără
/// episoade, cât se încarcă metadatele (vezi `Noctura::find_next`).
pub fn episodes_panel(
    state: &PlayerState,
    show: Option<&Show>,
    window: &Window,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    // Panoul încape între bara de sus și comenzile de jos.
    let height = (f32::from(window.viewport_size().height) - 260.).max(160.);
    let mut list = div()
        .id("player-episodes-list")
        .occlude()
        .absolute()
        .right(px(32.))
        .bottom(px(150.))
        .w(px(WIDTH))
        .max_h(px(height))
        .overflow_y_scroll()
        .p(px(12.))
        .rounded(px(12.))
        .bg(rgba(0x111626F2))
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(heading(tr("Episoade").to_string()));
    let Some(show) = show.filter(|show| show.item.id == state.item.id) else {
        return list.child(heading(tr("Se încarcă episoadele…").to_string()));
    };
    let current = state.item.episode.as_ref();
    for (index, episode) in show.episodes().iter().enumerate() {
        let playing = current.is_some_and(|current| is_current(current, episode));
        let label = format!(
            "{} · {}",
            EpisodeRef::of(episode).tag(),
            episode_name(episode)
        );
        list = list.child(row(index, label, playing, cx));
    }
    list
}

fn heading(text: String) -> Div {
    div()
        .px(px(12.))
        .py(px(8.))
        .text_size(px(14.))
        .text_color(rgb(TEXT_MUTED))
        .child(text)
}

/// Episodul care rulează e coral și nu face nimic la click.
fn row(index: usize, label: String, playing: bool, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let el = div()
        .id(("player-episode", index))
        .px(px(12.))
        .py(px(10.))
        .rounded(px(8.))
        .text_size(px(15.))
        .font_weight(FontWeight::MEDIUM)
        .child(label);
    if playing {
        return el.text_color(rgb(ACCENT));
    }
    let pick = cx.listener(move |noctura, _: &ClickEvent, window, cx| {
        noctura.switch_episode(index, window, cx)
    });
    el.text_color(rgb(TEXT))
        .cursor_pointer()
        .hover(|s| s.bg(rgba(0xFFFFFF14)))
        .on_press(pick)
}
