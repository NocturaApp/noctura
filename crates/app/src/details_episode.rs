//! Alegerea episodului la un serial: „‹ S1 E4 · Titlul episodului ›”. Variantele
//! de redare sunt ale fiecărui episod, deci la schimbare se cer din nou.
//! „Toate episoadele” duce la fereastra serialului, pe ecranul Seriale.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, Stateful, Styled, div, px, rgb,
};

use crate::details::DetailsState;
use crate::details_versions::BOX;
use crate::episode_ref::EpisodeRef;
use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::noctura_versions::chosen_episode;
use crate::theme::TEXT;

pub fn episode_picker(state: &DetailsState, cx: &mut Context<Noctura>) -> Option<Div> {
    let meta = state.details.meta.as_ref()?;
    let episode = chosen_episode(Some(meta), state.episode)?;
    let mut text = EpisodeRef::of(episode).tag();
    if !episode.title.is_empty() {
        text = format!("{text} · {}", episode.title);
    }
    let count = tr("Episodul {} din {}")
        .replacen("{}", &(state.episode + 1).to_string(), 1)
        .replacen("{}", &meta.episodes.len().to_string(), 1);
    let middle = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(text)
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(0x8A93AA))
                .child(count),
        );
    let picker = div()
        .px(px(10.))
        .py(px(10.))
        .flex()
        .items_center()
        .gap(px(12.))
        .rounded(px(10.))
        .bg(rgb(BOX))
        .child(arrow("episode-back", "chevron-left", -1, cx))
        .child(middle)
        .child(arrow("episode-next", "chevron-right", 1, cx))
        .child(all_button(cx));
    Some(picker)
}

/// Deschide fereastra serialului, cu toate episoadele și progresul lor.
fn all_button(cx: &mut Context<Noctura>) -> Stateful<Div> {
    div()
        .id("episode-all")
        .h(px(36.))
        .px(px(14.))
        .flex()
        .items_center()
        .rounded(px(18.))
        .border_1()
        .border_color(rgb(0x3A4258))
        .text_size(px(14.))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x252D42)))
        .on_press(
            cx.listener(|noctura, _: &ClickEvent, window, cx| {
                noctura.show_from_details(window, cx)
            }),
        )
        .child(tr("Toate episoadele"))
}

fn arrow(
    id: &'static str,
    name: &'static str,
    step: isize,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    div()
        .id(id)
        .size(px(40.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .on_press(cx.listener(move |noctura, _: &ClickEvent, _, cx| noctura.step_episode(step, cx)))
        .child(icon(name, 22., TEXT))
}
