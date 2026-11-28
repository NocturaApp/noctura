//! Butoanele ferestrei serialului: „Continuă” de la episodul la care ai rămas
//! (sau „Redă” de la primul) și „Păstrează serialul pe disc”, care oprește
//! ștergerea automată din cache, ca butonul din detalii.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div,
    px, rgb, rgba,
};

use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::series_show::Show;
use crate::series_words::continue_label;
use crate::theme::{ACCENT, BG, TEXT};

/// `None` cât încă nu se știu episoadele.
pub fn continue_button(show: &Show, cx: &mut Context<Noctura>) -> Option<Stateful<Div>> {
    let index = show.resume_index()?;
    let label = continue_label(show, show.episodes().get(index)?);
    let play = cx.listener(move |noctura, _: &ClickEvent, window, cx| {
        noctura.play_episode(index, window, cx)
    });
    let button = div()
        .id("series-continue")
        .flex()
        .items_center()
        .gap(px(12.))
        .h(px(52.))
        .pl(px(22.))
        .pr(px(28.))
        .rounded(px(8.))
        .bg(rgb(TEXT))
        .text_color(rgb(BG))
        .text_size(px(17.))
        .font_weight(FontWeight::BOLD)
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0xE6E6E6)))
        .on_press(play)
        .child(icon("play", 24., BG))
        .child(label);
    Some(button)
}

/// Conturul și textul se fac coral când serialul e păstrat, ca starea să se vadă.
pub fn keep_button(kept: bool, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let (label, color) = match kept {
        true => ("Serialul se păstrează pe disc", ACCENT),
        false => ("Păstrează serialul pe disc", TEXT),
    };
    let border = match kept {
        true => rgb(ACCENT),
        false => rgba(0xFFFFFFB3),
    };
    let toggle = cx.listener(|noctura, _: &ClickEvent, _, cx| noctura.toggle_keep_show(cx));
    div()
        .id("series-keep")
        .h(px(48.))
        .px(px(18.))
        .flex()
        .items_center()
        .rounded(px(8.))
        .border_2()
        .border_color(border)
        .bg(rgba(0x252D4266))
        .text_color(rgb(color))
        .text_size(px(15.))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .hover(|s| s.bg(rgba(0x252D42CC)))
        .on_press(toggle)
        .child(tr(label))
}
