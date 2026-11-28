//! Lista de capitole a unei părți: numărul, o imagine mică cu progresul, titlul,
//! ce s-a văzut din el și durata. Rândurile apar pe rând, la fiecare schimbare de parte.

use gpui::{
    Div, FontWeight, InteractiveElement, ObjectFit, ParentElement, Stateful, Styled, StyledImage,
    div, img, px, relative, rgb, rgba,
};

use crate::anim::fade_up_after;
use crate::catalog::art_path;
use crate::lang::tr;
use crate::series_data::{PARTS, TEXT_FAINT, watch};
use crate::theme::{ACCENT, TEXT_MUTED};

/// Linia dintre rânduri.
const LINE: u32 = 0x2A3247;
/// Imaginile mici ale primei părți; celelalte părți au doar o imagine fiecare.
const THUMBS: [&str; 6] = ["flash2", "flash4", "flash3", "flash", "flash5", "flash6"];

pub fn chapter_list(part: usize) -> Div {
    let mut list = div().flex().flex_col().border_t_1().border_color(rgb(LINE));
    for index in 0..PARTS[part].chapters {
        // Partea face parte din id, ca lista nouă să apară animată, nu brusc.
        let delay = (index as u64 * 35).min(500);
        list = list.child(fade_up_after(
            ("series-chapter", part * 100 + index),
            delay,
            div().child(chapter_row(part, index)),
        ));
    }
    list
}

fn chapter_row(part: usize, index: usize) -> Stateful<Div> {
    let p = &PARTS[part];
    let title = match p.titles.get(index) {
        Some(title) => title.to_string(),
        None => tr("Capitolul {}").replace("{}", &(index + 1).to_string()),
    };
    let thumb = match part {
        0 => THUMBS[index % THUMBS.len()],
        _ => p.art,
    };
    let seen = watch(part, index);
    // Capitolul început e scos în evidență, ca să se vadă de unde continui.
    let bg = match part == 0 && index == 3 {
        true => rgb(0x1B2234).into(),
        false => rgba(0x00000000),
    };

    let text = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(seen.color))
                .child(tr(seen.note)),
        );
    div()
        .id(("series-chapter-row", index))
        .flex()
        .items_center()
        .gap(px(18.))
        .py(px(14.))
        .px(px(12.))
        .border_b_1()
        .border_color(rgb(LINE))
        .bg(bg)
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x252D42)))
        .child(
            div()
                .w(px(28.))
                .flex_none()
                .text_center()
                .text_size(px(22.))
                .text_color(rgb(TEXT_FAINT))
                .child(format!("{}", index + 1)),
        )
        .child(thumbnail(thumb, seen.progress))
        .child(text)
        .child(
            div()
                .text_size(px(14.))
                .text_color(rgb(TEXT_MUTED))
                .child("≈ 20 min"),
        )
}

/// Imaginea 160×90 cu bara de progres jos; fără progres, bara nu se vede deloc.
fn thumbnail(art: &'static str, progress: f32) -> Div {
    let mut el = div()
        .relative()
        .flex_none()
        .w(px(160.))
        .h(px(90.))
        .rounded(px(6.))
        .overflow_hidden()
        .bg(rgb(0x1B2234))
        .child(
            img(art_path(art))
                .absolute()
                .size_full()
                .rounded(px(6.))
                .object_fit(ObjectFit::Cover),
        );
    if progress > 0. {
        let fill = div().h_full().w(relative(progress)).bg(rgb(ACCENT));
        el = el.child(
            div()
                .absolute()
                .bottom_0()
                .w_full()
                .h(px(4.))
                .rounded_b(px(6.))
                .bg(rgba(0xFFFFFF33))
                .child(fill.rounded_b(px(6.))),
        );
    }
    el
}
