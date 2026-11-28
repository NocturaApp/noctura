//! Caseta „Se redă automat …”: ce sursă am ales și de ce, plus lista din care
//! se poate alege alta. Alegem după viteza măsurată, nu doar după seederi.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Styled, div, px, rgb,
};

use crate::demo_related;
use crate::details::DetailsState;
use crate::details_version_list::version_list;
use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::lang::tr;
use crate::swell::Swell;
use crate::theme::{SAFE, TEXT_MUTED};

pub const BOX: u32 = 0x1F2638;
pub const LINE: u32 = 0x2A3247;

pub fn versions(state: &DetailsState, cx: &mut Context<Swell>) -> Div {
    let all = demo_related::versions();
    let picked = &all[state.picked];
    let (how, why) = match state.picked {
        0 => (
            "Se redă automat",
            "Cea mai rapidă din 4 surse găsite: 412 seederi, 6,8 MB/s măsurat acum.",
        ),
        _ => (
            "Se redă",
            "Ales de tine. Revii oricând la alegerea automată.",
        ),
    };
    let toggle_label = match state.versions_open {
        true => "Ascunde",
        false => "Alege altă versiune",
    };
    let toggle = div()
        .id("toggle-versions")
        .px(px(14.))
        .py(px(10.))
        .rounded(px(8.))
        .text_size(px(14.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(TEXT_MUTED))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(LINE)))
        .on_press(cx.listener(|swell, _: &ClickEvent, _, cx| {
            swell.change_details(|s| s.versions_open = !s.versions_open, cx)
        }))
        .child(tr(toggle_label));

    let summary = div()
        .px(px(18.))
        .py(px(16.))
        .flex()
        .items_center()
        .gap(px(12.))
        .child(icon("check", 20., SAFE))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(format!(
                    "{} {} · {}",
                    tr(how),
                    picked.quality,
                    tr(picked.source)
                ))
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(rgb(0x8A93AA))
                        .child(tr(why)),
                ),
        )
        .child(toggle);

    let mut el = div()
        .flex()
        .flex_col()
        .rounded(px(10.))
        .bg(rgb(BOX))
        .child(summary);
    if state.versions_open {
        el = el.child(version_list(&all, state.picked, cx));
    }
    el
}
