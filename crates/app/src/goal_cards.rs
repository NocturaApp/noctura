//! Cele două alegeri din `goal.rs`, ca două carduri cu avantajele (bifă verde)
//! și dezavantajele (semn galben) scrise pe față. Aceleași carduri apar la prima
//! pornire (`setup_quality.rs`) și în Setări → Redare, ca omul să le recunoască.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Styled, div, px,
    relative, rgb, rgba,
};

use crate::controls::radio;
use crate::focus_press::OnPress;
use crate::goal::{GOALS, GoalText};
use crate::icon::icon;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::theme::{ACCENT, SAFE, SURFACE, TEXT_MUTED, WARN};

/// `id` deosebește cardurile din configurare de cele din Setări.
pub fn goal_cards(noctura: &Noctura, id: &'static str, cx: &mut Context<Noctura>) -> Div {
    let mut list = div().flex().flex_col().gap(px(10.));
    for (index, text) in GOALS.iter().enumerate() {
        let goal = text.goal;
        let pick = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
            noctura.prefs.goal = goal;
            cx.notify();
        });
        let on = noctura.prefs.goal == goal;
        list = list.child(card(on, text).id((id, index)).on_press(pick));
    }
    list
}

fn card(on: bool, text: &GoalText) -> Div {
    let (border, hovered) = match on {
        true => (ACCENT, ACCENT),
        false => (0x2A3247, 0x4A536B),
    };
    let mut lines = div().flex_1().min_w(px(0.)).flex().flex_col().gap(px(8.));
    lines = lines.child(title(text));
    for pro in text.pros {
        lines = lines.child(line("check", SAFE, pro));
    }
    for con in text.cons {
        lines = lines.child(line("setup-warning", WARN, con));
    }
    div()
        .flex()
        .items_start()
        .gap(px(16.))
        .px(px(20.))
        .py(px(16.))
        .rounded(px(12.))
        .bg(rgb(SURFACE))
        .border_1()
        .border_color(rgb(border))
        .cursor_pointer()
        .hover(move |s| s.border_color(rgb(hovered)))
        .child(div().pt(px(2.)).child(radio(on)))
        .child(lines)
}

fn title(text: &GoalText) -> Div {
    let mut row = div().flex().items_center().gap(px(10.)).mb(px(2.)).child(
        div()
            .text_size(px(16.))
            .font_weight(FontWeight::BOLD)
            .child(tr(text.label)),
    );
    if !text.tag.is_empty() {
        row = row.child(
            div()
                .px(px(8.))
                .py(px(2.))
                .rounded(px(4.))
                .bg(rgba(0xFF7A5926))
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(ACCENT))
                .child(tr(text.tag)),
        );
    }
    row
}

/// Un avantaj sau un dezavantaj: semnul în stânga, fraza lângă el.
fn line(mark: &'static str, color: u32, about: &'static str) -> Div {
    div()
        .flex()
        .items_start()
        .gap(px(10.))
        .child(div().pt(px(2.)).flex_none().child(icon(mark, 15., color)))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .text_size(px(14.))
                .line_height(relative(1.45))
                .text_color(rgb(TEXT_MUTED))
                .child(tr(about)),
        )
}
