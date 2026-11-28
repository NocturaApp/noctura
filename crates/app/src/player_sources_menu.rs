//! „Altă sursă” din player: butonul din rândul de comenzi deschide un panou în
//! dreapta cu cele mai bune surse ale titlului, cea care rulează în coral. Când
//! sursa aleasă se oprește din descărcat sau are alt sunet decât voiai, schimbi
//! fișierul fără să ieși din film (`noctura_source_switch.rs`).

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px, rgb, rgba,
};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::pick_group::key;
use crate::player::PlayerState;
use crate::player_buttons::button;
use crate::player_subs_menu::heading;
use crate::theme::{ACCENT, TEXT, TEXT_MUTED};
use crate::version_look::look;
use crate::versions::Version;

pub fn sources_button(state: &PlayerState, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let color = match state.sources_menu {
        true => ACCENT,
        false => TEXT,
    };
    let click = cx.listener(|noctura, _: &ClickEvent, _, cx| {
        if let Some(player) = &mut noctura.player {
            player.sources_menu = !player.sources_menu;
            player.subs_menu = false;
            player.stats = false;
            player.episodes = false;
            player.wake();
        }
        cx.notify();
    });
    let label = tr("Altă sursă").to_string();
    button("player-sources", "player-sources", label, 28., color).on_click(click)
}

/// Stă unde stau și celelalte panouri din dreapta; doar unul e deschis.
pub fn sources_panel(
    state: &PlayerState,
    window: &Window,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let height = (f32::from(window.viewport_size().height) - 260.).clamp(160., 440.);
    let playing = state.item.stream.as_ref().map(key);
    let mut panel = div()
        .id("player-sources-menu")
        .occlude()
        .absolute()
        .right(px(32.))
        .bottom(px(150.))
        .w(px(360.))
        .max_h(px(height))
        .overflow_y_scroll()
        .p(px(12.))
        .rounded(px(12.))
        .bg(rgba(0x111626F2))
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(heading(tr("Altă sursă")));
    for (index, version) in state.sources.iter().enumerate() {
        let current = playing.as_deref() == Some(key(&version.play).as_str());
        panel = panel.child(source_row(index, version, current, cx));
    }
    panel
}

/// „1080p · 2.76 GB · 1376 seederi” mare, iar numele fișierului mărunt dedesubt.
fn source_row(
    index: usize,
    version: &Version,
    current: bool,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let color = match current {
        true => ACCENT,
        false => TEXT,
    };
    let parts = look(&version.label, &version.addon);
    let mut words = Vec::new();
    if !parts.quality.is_empty() {
        words.push(parts.quality.clone());
    }
    if !parts.size.is_empty() {
        words.push(parts.size.clone());
    }
    if !parts.seeders.is_empty() {
        words.push(tr("{} seederi").replace("{}", &parts.seeders));
    }
    let pick = cx.listener(move |noctura, _: &ClickEvent, window, cx| {
        noctura.switch_source(index, window, cx);
        cx.notify();
    });
    let mut el = div()
        .id(("player-source", index))
        .px(px(12.))
        .py(px(8.))
        .rounded(px(8.))
        .flex()
        .flex_col()
        .gap(px(2.))
        .hover(|s| s.bg(rgba(0xFFFFFF14)))
        .child(
            div()
                .text_size(px(15.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(color))
                .child(words.join(" · ")),
        )
        .child(
            div()
                .truncate()
                .text_size(px(12.))
                .text_color(rgb(TEXT_MUTED))
                .child(parts.file),
        );
    // Sursa care rulează deja nu se mai pornește o dată.
    if !current {
        el = el.cursor_pointer().on_press(pick);
    }
    el
}
