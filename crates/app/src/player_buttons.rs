//! Butoanele rotunde din rândul de comenzi al playerului. Fiecare e o iconiță de
//! 52×52 care se luminează la hover; ce face îl leagă `player_controls.rs`.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px, rgba,
};

use crate::icon::icon;
use crate::player::PlayerState;
use crate::swell::Swell;
use crate::theme::TEXT;

/// Forma comună a butoanelor. Fără acțiune e butonul de subtitrări, care încă nu există.
pub fn button(id: &'static str, icon_name: &str, size: f32, color: u32) -> Stateful<Div> {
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
        .child(icon(icon_name, size, color))
}

/// Un buton alb care schimbă ceva în starea playerului, la click.
pub fn player_button(
    id: &'static str,
    icon_name: &str,
    size: f32,
    action: fn(&mut PlayerState),
    cx: &mut Context<Swell>,
) -> Stateful<Div> {
    let click = cx.listener(move |swell, _: &ClickEvent, _, cx| {
        if let Some(player) = &mut swell.player {
            action(player);
            player.wake();
        }
        cx.notify();
    });
    button(id, icon_name, size, TEXT).on_click(click)
}

/// Ecranul complet ține de fereastră, nu de player, deci are butonul lui.
pub fn fullscreen_button(window: &Window, cx: &mut Context<Swell>) -> Stateful<Div> {
    let name = match window.is_fullscreen() {
        true => "player-fullscreen-exit",
        false => "player-fullscreen",
    };
    let click = cx.listener(|_, _: &ClickEvent, window, cx| {
        window.toggle_fullscreen();
        cx.notify();
    });
    button("player-fullscreen", name, 28., TEXT).on_click(click)
}
