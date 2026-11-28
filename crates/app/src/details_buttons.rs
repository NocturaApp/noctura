//! Butoanele din fereastra de detalii: „Redă”, „Lista mea” (+ / ✓) și
//! „Păstrează pe disc”, care oprește ștergerea automată din cache.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, div, px, rgb, rgba,
};

use crate::details::DetailsState;
use crate::icon::icon;
use crate::lang::tr;
use crate::swell::Swell;
use crate::theme::{ACCENT, BG, TEXT, TEXT_MUTED};

pub fn buttons(state: &DetailsState, cx: &mut Context<Swell>) -> Div {
    let play_label = match state.details.resume_at {
        Some(at) => tr("Redă de la {}").replace("{}", tr(at)),
        None => tr("Redă").to_string(),
    };
    let play = div()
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
        .child(icon("play", 24., BG))
        .child(play_label);

    let list_icon = match state.in_list {
        true => "check",
        false => "plus",
    };
    let list = round_toggle("toggle-list", list_icon, TEXT)
        .on_click(cx.listener(|swell, _: &ClickEvent, _, cx| swell.toggle_in_list(cx)));

    let keep_color = match state.keep {
        true => ACCENT,
        false => TEXT,
    };
    let keep = round_toggle("toggle-keep", "download", keep_color).on_click(
        cx.listener(|swell, _: &ClickEvent, _, cx| swell.change_details(|s| s.keep = !s.keep, cx)),
    );

    let mut row = div()
        .flex()
        .items_center()
        .gap(px(12.))
        .child(play)
        .child(list)
        .child(keep);
    if state.keep {
        row = row.child(
            div()
                .text_size(px(14.))
                .text_color(rgb(TEXT_MUTED))
                .child(tr("Păstrat pe disc, nu se șterge automat")),
        );
    }
    row
}

/// Buton rotund cu contur; conturul ia culoarea iconiței, ca starea „apăsat” să se vadă.
fn round_toggle(id: &'static str, name: &str, color: u32) -> Stateful<Div> {
    let border = match color == TEXT {
        true => rgba(0xFFFFFFB3),
        false => rgb(color).into(),
    };
    div()
        .id(id)
        .size(px(48.))
        .rounded_full()
        .border_2()
        .border_color(border)
        .bg(rgba(0x252D4266))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.bg(rgba(0x252D42CC)))
        .child(icon(name, 22., color))
}
