//! Eticheta mică ce apare când ții mouse-ul pe un buton fără text (playerul are
//! doar iconițe), ca să știi ce face și ce tastă îl înlocuiește.
//!
//! GPUI pune eticheta chiar sub vârful săgeții; spațiul gol de sus o coboară sub
//! cursor, ca să nu fie acoperită de el. Jos în fereastră, GPUI o mută deasupra
//! mouse-ului singur.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, SharedString, Styled,
    Window, div, px, rgb, rgba,
};

use crate::theme::TEXT;

pub struct Tip {
    text: SharedString,
}

impl Render for Tip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().pt(px(22.)).child(
            div()
                .px(px(10.))
                .py(px(6.))
                .rounded(px(6.))
                .bg(rgba(0x111626F2))
                .text_size(px(13.))
                .text_color(rgb(TEXT))
                .child(self.text.clone()),
        )
    }
}

/// Pentru `.tooltip(tip(...))`; textul e deja tradus.
pub fn tip(text: String) -> impl Fn(&mut Window, &mut App) -> AnyView {
    move |_, cx| {
        let text = SharedString::from(text.clone());
        cx.new(|_| Tip { text }).into()
    }
}
