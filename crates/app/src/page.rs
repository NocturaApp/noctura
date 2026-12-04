//! Rama comună a ecranelor în afară de Acasă: meniul de sus, cu fundal plin, și
//! sub el o zonă care se derulează. Doar conținutul apare animat la schimbarea
//! ecranului; meniul rămâne pe loc, ca să nu clipească la fiecare filă.

use gpui::{
    Context, Div, FontWeight, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    Window, div, px,
};

use crate::anim::fade_up;
use crate::focus_scroll::scroll_area;
use crate::footer::app_footer;
use crate::lang::tr;
use crate::layout;
use crate::noctura::Noctura;
use crate::this_computer::on_this_computer;
use crate::top_nav::top_nav;

/// `id` trebuie să fie diferit pentru fiecare ecran: GPUI ține minte poziția de
/// derulare după el, iar fiecare ecran pornește de sus.
pub fn page(
    id: &'static str,
    noctura: &Noctura,
    content: impl IntoElement,
    window: &Window,
    cx: &mut Context<Noctura>,
) -> Div {
    let body = div()
        .px(px(layout::side()))
        .pt(px(layout::pick(36., 20.)))
        .pb(px(72.))
        .child(content)
        .child(app_footer());
    let scroll = scroll_area(id)
        .flex_1()
        .min_h(px(0.))
        .overflow_y_scroll()
        .child(fade_up(("page", noctura.visit), 16., body));
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(top_nav(noctura, true, window, cx))
        .child(scroll)
}

/// Titlul mare de la începutul unui ecran, cu o linie de explicație dedesubt.
pub fn page_title(title: &'static str, note: &'static str) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .text_size(px(layout::pick(40., 30.)))
                .font_weight(FontWeight::BOLD)
                .child(tr(title)),
        )
        .child(
            div()
                .text_size(px(15.))
                .text_color(gpui::rgb(crate::theme::TEXT_MUTED))
                // „pe acest Mac” din Lista mea devine „pe acest PC” pe Windows.
                .child(on_this_computer(tr(note))),
        )
}
