//! Butoanele ferestrei serialului: „Continuă” de la capitolul început și
//! „Păstrează partea întreagă pe disc”, care oprește ștergerea automată din cache.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div,
    px, rgb, rgba,
};

use crate::demo_torrents::demo_item;
use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::lang::tr;
use crate::swell::Swell;
use crate::theme::{ACCENT, BG, TEXT};

/// Pornește capitolul la care s-a rămas. Datele demo au început doar capitolul 4
/// din prima parte, deci titlul și imaginea sunt ale lui.
pub fn continue_button(cx: &mut Context<Swell>) -> Stateful<Div> {
    let play = cx.listener(|swell, _: &ClickEvent, window, cx| {
        if let Some(item) = demo_item("Flash Gordon · Cap. 4") {
            swell.play(item, window, cx)
        }
    });
    div()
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
        .child(tr("Continuă: Capitolul 4"))
}

/// Conturul și textul se fac coral când partea e păstrată, ca starea să se vadă.
pub fn keep_button(part: usize, kept: bool, cx: &mut Context<Swell>) -> Stateful<Div> {
    let (label, color) = match kept {
        true => ("Partea întreagă se păstrează pe disc", ACCENT),
        false => ("Păstrează partea întreagă pe disc", TEXT),
    };
    let border = match kept {
        true => rgb(ACCENT).into(),
        false => rgba(0xFFFFFFB3),
    };
    let toggle = cx.listener(move |swell, _: &ClickEvent, _, cx| {
        swell.series.kept[part] = !swell.series.kept[part];
        cx.notify();
    });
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
