//! Bucățile filei „Subtitrări”: previzualizarea și rândurile de butoane. Separat
//! de `settings_subtitles.rs`, ca fiecare fișier să rămână scurt.
//!
//! Previzualizarea imită ce face mpv (`player_mpv_subs.rs`): aceleași mărimi
//! relative, aceleași culori, caseta neagră. Conturul mpv nu are pereche în GPUI,
//! așa că „Contur” se vede ca text simplu pe fundalul închis.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div,
    linear_color_stop, linear_gradient, px, rgb, rgba,
};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::settings_parts::RING;
use crate::settings_subs_preview::{FRAME, pro_line};
use crate::subs_pro::SubPro;
use crate::subs_style::{Part, SubStyle, choices};
use crate::theme::{ACCENT, SURFACE, TEXT, TEXT_MUTED};

/// Un dreptunghi ca un cadru de film, cu o replică jos sau mai sus.
pub fn preview(style: SubStyle, pro: &SubPro) -> Div {
    let (line, bottom) = match pro.on {
        true => pro_line(pro),
        false => simple_line(style),
    };
    let shade = linear_gradient(
        160.,
        linear_color_stop(rgb(0x3A4A6B), 0.),
        linear_color_stop(rgb(0x121826), 1.),
    );
    div()
        .relative()
        .h(px(FRAME))
        .rounded(px(12.))
        .overflow_hidden()
        .bg(shade)
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom(px(bottom))
                .flex()
                .justify_center()
                .child(line),
        )
}

/// Replica alegerilor simple și cât de sus stă.
fn simple_line(style: SubStyle) -> (Div, f32) {
    let scale = [0.75, 1., 1.3, 1.7];
    let size = 20. * scale.get(style.size).unwrap_or(&1.);
    let color = match style.color {
        1 => 0xFFE14D,
        _ => 0xFFFFFF,
    };
    let mut line = div()
        .px(px(8.))
        .py(px(2.))
        .text_size(px(size))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(color))
        .child(tr("Așa vor arăta subtitrările în film."));
    if style.back == 1 {
        line = line.bg(rgba(0x000000C0));
    }
    let bottom = match style.place {
        1 => 44.,
        _ => 16.,
    };
    (line, bottom)
}

pub fn choice_row(
    part: Part,
    name: &'static str,
    number: usize,
    style: SubStyle,
    cx: &mut Context<Noctura>,
) -> Div {
    let mut row = div().flex().items_center().gap(px(10.)).child(
        div()
            .w(px(120.))
            .flex_none()
            .text_size(px(15.))
            .text_color(rgb(TEXT_MUTED))
            .child(tr(name)),
    );
    for (choice, label) in choices(part).iter().enumerate() {
        let chosen = style.get(part) == choice;
        row = row.child(chip(number * 10 + choice, label, chosen, part, choice, cx));
    }
    row
}

/// Varianta aleasă are conturul coral, ca modurile de stocare.
fn chip(
    id: usize,
    label: &'static str,
    chosen: bool,
    part: Part,
    choice: usize,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let pick = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
        noctura.set_sub_style(part, choice);
        cx.notify();
    });
    let ring = match chosen {
        true => ACCENT,
        false => RING,
    };
    div()
        .id(("settings-subs-look", id))
        .px(px(16.))
        .py(px(8.))
        .rounded(px(8.))
        .border_2()
        .border_color(rgb(ring))
        .bg(rgb(SURFACE))
        .text_size(px(14.))
        .text_color(rgb(TEXT))
        .cursor_pointer()
        .on_press(pick)
        .child(tr(label))
}
