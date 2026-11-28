//! Mesajul scurt din mijlocul ecranului, „Volum 60%” sau „Sunet oprit”, când
//! sunetul se schimbă de la tastatură. Stă peste comenzi, ca să se vadă și
//! când ele sunt ascunse, și dispare singur după aproximativ o secundă.

use gpui::{Div, FontWeight, ParentElement, Styled, div, px, rgba};

use crate::icon::icon;
use crate::lang::tr;
use crate::player::PlayerState;
use crate::theme::TEXT;

pub fn volume_hud(state: &PlayerState) -> Div {
    let text = match state.muted {
        true => tr("Sunet oprit").to_string(),
        false => {
            let percent = format!("{:.0}", state.volume * 100.);
            tr("Volum {}%").replace("{}", &percent)
        }
    };
    let card = div()
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(22.))
        .py(px(14.))
        .rounded(px(12.))
        .bg(rgba(0x111626D9))
        .text_size(px(18.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(icon(state.volume_icon(), 26., TEXT))
        .child(text);
    div()
        .absolute()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .opacity(state.volume_hud_opacity())
        .child(card)
}
