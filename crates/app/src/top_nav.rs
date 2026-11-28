//! Meniul de sus: logo, filele principale și, în dreapta, căutare, descărcări,
//! starea protecției IP și profilul. Pe Acasă stă transparent peste imaginea
//! mare; pe celelalte ecrane are fundal plin, ca textul să nu treacă pe sub el.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled,
    Window, div, linear_color_stop, linear_gradient, px, rgb, rgba,
};

use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::lang::tr;
use crate::layout;
use crate::swell::{Screen, Swell};
use crate::theme::{ACCENT, BG, TEXT, TEXT_MUTED};
use crate::top_nav_actions::actions;

pub fn top_nav(swell: &Swell, solid: bool, window: &Window, cx: &mut Context<Swell>) -> Div {
    // Lăsăm loc în stânga pentru butoanele ferestrei de pe macOS. În ecran
    // complet ele dispar, iar logo-ul se aliniază cu textul de dedesubt.
    let left = match window.is_fullscreen() {
        true => layout::side(),
        false => 96.,
    };
    let bar = div()
        .flex_none()
        .w_full()
        .h(px(72.))
        .pl(px(left))
        .pr(px(layout::side()))
        .flex()
        .items_center()
        .gap(px(32.));
    let bar = match solid {
        true => bar.bg(rgb(BG)).border_b_1().border_color(rgb(0x1A2133)),
        false => bar.bg(linear_gradient(
            180.,
            linear_color_stop(rgba(0x000000B3), 0.),
            linear_color_stop(rgba(0x00000000), 1.),
        )),
    };
    let bar = bar.child(logo(cx));
    // Pe ferestre înguste filele stau în meniul cu trei linii (vezi `menu_pages.rs`).
    let bar = match layout::compact() {
        true => bar,
        false => bar.child(tabs(swell.screen, cx)),
    };
    bar
        // Distanțierul împinge butoanele la dreapta. Nu folosim `ml_auto()`: în GPUI
        // o margine automată anulează și `gap`-ul, iar logo-ul se lipea de file.
        .child(div().flex_1())
        .child(actions(swell, window, cx))
}

/// Logo-ul duce înapoi pe Acasă, ca pe orice site.
fn logo(cx: &mut Context<Swell>) -> Stateful<Div> {
    div()
        .id("logo")
        .flex()
        .items_center()
        .gap(px(8.))
        .text_size(px(24.))
        .font_weight(FontWeight::BOLD)
        .cursor_pointer()
        .on_press(
            cx.listener(|swell, _: &ClickEvent, window, cx| {
                swell.open_tab(Screen::Home, window, cx)
            }),
        )
        .child(icon("logo", 28., ACCENT))
        .child("Swell")
}

fn tabs(current: Screen, cx: &mut Context<Swell>) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(22.))
        .text_size(px(15.))
        .child(tab("Acasă", Screen::Home, current, cx))
        .child(tab("Filme", Screen::Movies, current, cx))
        .child(tab("Seriale", Screen::Series, current, cx))
        .child(tab("Poze", Screen::Photos, current, cx))
        .child(tab("Lista mea", Screen::MyList, current, cx))
}

/// O filă; cea activă e albă și are o linie coral dedesubt.
fn tab(
    label: &'static str,
    screen: Screen,
    current: Screen,
    cx: &mut Context<Swell>,
) -> Stateful<Div> {
    let active = screen == current;
    let (color, weight) = match active {
        true => (TEXT, FontWeight::BOLD),
        false => (TEXT_MUTED, FontWeight::MEDIUM),
    };
    let underline = match active {
        true => rgb(ACCENT),
        false => rgba(0x00000000),
    };
    div()
        .id(label)
        .py(px(10.))
        .border_b_2()
        .border_color(underline)
        .text_color(rgb(color))
        .font_weight(weight)
        .cursor_pointer()
        .hover(|s| s.text_color(rgb(TEXT)))
        .on_press(
            cx.listener(move |swell, _: &ClickEvent, window, cx| {
                swell.open_tab(screen, window, cx)
            }),
        )
        .child(tr(label))
}
