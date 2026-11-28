//! Pasul „Surse”: de unde vin titlurile, subtitrările și variantele de redare.
//! Fiecare sursă are un comutator; una stricată arată de ce nu merge și nu se
//! poate porni, ca utilizatorul să nu creadă că a greșit el ceva.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div,
    px, relative, rgb,
};

use crate::controls::switch;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::prefs::Source;
use crate::setup_heading::step_heading;
use crate::swell::Swell;
use crate::theme::{SURFACE, TEXT_MUTED};

pub fn sources(swell: &Swell, cx: &mut Context<Swell>) -> Div {
    let mut list = div().flex().flex_col().gap(px(10.));
    for (i, source) in swell.prefs.sources.iter().enumerate() {
        let mut row = source_row(i, source);
        if source.broken.is_none() {
            row =
                row.cursor_pointer()
                    .on_press(cx.listener(move |swell, _: &ClickEvent, _, cx| {
                        let source = &mut swell.prefs.sources[i];
                        source.enabled = !source.enabled;
                        cx.notify();
                    }));
        }
        list = list.child(row);
    }
    div()
        .max_w(px(640.))
        .flex()
        .flex_col()
        .gap(px(20.))
        .child(step_heading(
            3,
            "Surse",
            "Swell caută filme în sursele pornite aici. Poți adăuga altele oricând din Setări.",
        ))
        .child(list)
}

fn source_row(index: usize, source: &Source) -> Stateful<Div> {
    let about_color = match source.broken {
        Some(_) => 0xF59E8B,
        None => TEXT_MUTED,
    };
    let texts = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(3.))
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::BOLD)
                .child(tr(source.name)),
        )
        .child(
            div()
                .text_size(px(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(0x8A93AA))
                .child(tr(source.kind)),
        )
        .child(
            div()
                .text_size(px(14.))
                .line_height(relative(1.4))
                .text_color(rgb(about_color))
                .child(tr(source.about)),
        );
    let toggle = match source.broken {
        Some(_) => switch(false).opacity(0.4),
        None => switch(source.enabled),
    };
    div()
        .id(("setup-source", index))
        .flex()
        .items_center()
        .gap(px(16.))
        .px(px(20.))
        .py(px(14.))
        .rounded(px(12.))
        .bg(rgb(SURFACE))
        .border_1()
        .border_color(rgb(0x2A3247))
        .child(badge(source))
        .child(texts)
        .child(toggle)
}

/// Pătratul colorat cu prima literă a numelui (sar peste paranteze și alte semne).
fn badge(source: &Source) -> Div {
    let mut letter = String::new();
    for c in tr(source.name).chars() {
        if c.is_alphanumeric() {
            letter.push(c);
            break;
        }
    }
    div()
        .size(px(44.))
        .flex_none()
        .rounded(px(10.))
        .bg(rgb(source.color))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(18.))
        .font_weight(FontWeight::BOLD)
        .child(letter)
}
