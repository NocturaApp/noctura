//! Butoanele rotunde din rândul de comenzi al playerului. Fiecare e o iconiță de
//! 52×52 care se luminează la hover și își spune numele într-o etichetă
//! (`tooltip.rs`); ce face îl leagă `player_controls.rs`.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px, rgba,
};

use crate::icon::icon;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::player::PlayerState;
use crate::theme::TEXT;
use crate::tooltip::tip;

/// Forma comună a butoanelor; acțiunea o pune cine îl folosește. `label` e deja
/// tradus, ca să poată purta și tasta: „Pauză (Spațiu)”.
pub fn button(
    id: &'static str,
    icon_name: &str,
    label: String,
    size: f32,
    color: u32,
) -> Stateful<Div> {
    div()
        .id(id)
        .size(px(52.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .hover(|s| s.bg(rgba(0xFFFFFF1A)))
        .tooltip(tip(label))
        .child(icon(icon_name, size, color))
}

/// Un buton alb care schimbă ceva în starea playerului, la click.
pub fn player_button(
    id: &'static str,
    icon_name: &str,
    label: String,
    size: f32,
    action: fn(&mut PlayerState),
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let click = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
        if let Some(player) = &mut noctura.player {
            action(player);
            player.wake();
        }
        cx.notify();
    });
    button(id, icon_name, label, size, TEXT).on_click(click)
}

/// Ecranul complet ține de fereastră, nu de player, deci are butonul lui.
pub fn fullscreen_button(window: &Window, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let (name, label) = match window.is_fullscreen() {
        true => ("player-fullscreen-exit", tr("Ieși din ecran complet (F)")),
        false => ("player-fullscreen", tr("Ecran complet (F)")),
    };
    let click = cx.listener(|_, _: &ClickEvent, window, cx| {
        window.toggle_fullscreen();
        cx.notify();
    });
    button("player-fullscreen", name, label.to_string(), 28., TEXT).on_click(click)
}
