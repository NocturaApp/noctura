//! Rotița din mijlocul playerului cât filmul se încarcă: la pornire, cât se
//! pregătește torrentul, și când redarea așteaptă bucata următoare. Fără ea,
//! playerul arăta doar imaginea titlului și părea blocat.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, Div, ParentElement, Styled, Transformation, div, percentage, px, rgba,
};

use crate::icon::icon;
use crate::player::PlayerState;
use crate::theme::TEXT;

pub fn spinner(state: &PlayerState) -> Div {
    let layer = div().absolute().size_full();
    if !state.loading() {
        return layer;
    }
    let turn = Animation::new(Duration::from_millis(900)).repeat();
    let wheel = icon("spinner", 40., TEXT).with_animation("player-spinner", turn, |el, t| {
        el.with_transformation(Transformation::rotate(percentage(t)))
    });
    let disc = div()
        .size(px(76.))
        .rounded_full()
        .bg(rgba(0x0B0F1AB3))
        .flex()
        .items_center()
        .justify_center()
        .child(wheel);
    layer.flex().items_center().justify_center().child(disc)
}

impl PlayerState {
    /// Se încarcă doar cât filmul ar trebui să ruleze: pe pauză sau cu un mesaj
    /// de eroare pe ecran, rotița n-ar spune adevărul.
    pub fn loading(&self) -> bool {
        if !self.playing || self.notice.is_some() {
            return false;
        }
        match &self.video {
            Some(video) => video.waiting(),
            None => false,
        }
    }
}
