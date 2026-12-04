//! Rotița din mijlocul playerului cât filmul se încarcă: la pornire, cât se
//! pregătește torrentul, și când redarea așteaptă bucata următoare. Fără ea,
//! playerul arăta doar imaginea titlului și părea blocat. Când știm cât s-a
//! încărcat (`player_percent.rs`), procentul stă în mijlocul rotiței.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, Div, FontWeight, ParentElement, Styled, Transformation, div,
    percentage, px, rgba,
};

use crate::icon::icon;
use crate::player::PlayerState;
use crate::theme::TEXT;

/// Discul e destul de mare cât să încapă „100%” în inelul rotiței.
const DISC: f32 = 96.;

pub fn spinner(state: &PlayerState, percent: Option<u32>) -> Div {
    let layer = div().absolute().size_full();
    if !state.loading() {
        return layer;
    }
    let turn = Animation::new(Duration::from_millis(900)).repeat();
    let ring = match percent {
        Some(_) => icon("spinner-thin", DISC - 12., TEXT),
        None => icon("spinner", 40., TEXT),
    };
    let wheel = ring.with_animation("player-spinner", turn, |el, t| {
        el.with_transformation(Transformation::rotate(percentage(t)))
    });
    let mut disc = div()
        .relative()
        .size(px(DISC))
        .rounded_full()
        .bg(rgba(0x0B0F1AB3))
        .flex()
        .items_center()
        .justify_center()
        .child(wheel);
    if let Some(percent) = percent {
        disc = disc.child(number(percent));
    }
    layer.flex().items_center().justify_center().child(disc)
}

/// Cifra stă peste rotiță, în mijlocul discului, și nu se rotește cu ea.
fn number(percent: u32) -> Div {
    div()
        .absolute()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(20.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(gpui::rgb(TEXT))
        .child(format!("{percent}%"))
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
