//! Meniul de sus: logo, filele principale și, în dreapta, căutare, descărcări,
//! starea protecției IP și profilul. Stă transparent peste imaginea mare.

use gpui::{
    Div, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled, div,
    linear_color_stop, linear_gradient, px, rgb, rgba,
};

use crate::icon::icon;
use crate::theme::{ACCENT, TEXT, TEXT_MUTED};
use crate::top_nav_actions::actions;

pub fn top_nav() -> impl IntoElement {
    let tabs = div()
        .flex()
        .items_center()
        .gap(px(22.))
        .text_size(px(15.))
        .child(tab("Acasă", true))
        .child(tab("Filme", false))
        .child(tab("Seriale", false))
        .child(tab("Poze", false))
        .child(tab("Lista mea", false));

    // Lăsăm loc în stânga pentru butoanele ferestrei de pe macOS.
    div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(72.))
        .pl(px(96.))
        .pr(px(48.))
        .flex()
        .items_center()
        .gap(px(32.))
        .bg(linear_gradient(
            180.,
            linear_color_stop(rgba(0x000000B3), 0.),
            linear_color_stop(rgba(0x00000000), 1.),
        ))
        .child(logo())
        .child(tabs)
        // Distanțierul împinge butoanele la dreapta. Nu folosim `ml_auto()`: în GPUI
        // o margine automată anulează și `gap`-ul, iar logo-ul se lipea de file.
        .child(div().flex_1())
        .child(actions())
}

fn logo() -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .text_size(px(24.))
        .font_weight(FontWeight::BOLD)
        .child(icon("logo", 28., ACCENT))
        .child("Swell")
}

fn tab(label: &'static str, active: bool) -> Div {
    let (color, weight) = match active {
        true => (TEXT, FontWeight::BOLD),
        false => (TEXT_MUTED, FontWeight::MEDIUM),
    };
    div()
        .py(px(10.))
        .text_color(rgb(color))
        .font_weight(weight)
        .cursor_pointer()
        .hover(|s| s.text_color(rgb(TEXT)))
        .child(label)
}
