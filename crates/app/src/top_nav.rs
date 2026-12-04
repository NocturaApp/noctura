//! Meniul de sus: logo, filele principale și, în dreapta, căutare, descărcări,
//! starea protecției IP și profilul. Pe Acasă stă transparent peste imaginea
//! mare; pe celelalte ecrane are fundal plin, ca textul să nu treacă pe sub el.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled,
    Window, div, linear_color_stop, linear_gradient, px, rgb, rgba,
};

use crate::focus_press::OnPress;
use crate::icon::app_icon;
use crate::lang::tr;
use crate::layout;
use crate::noctura::{Noctura, Screen};
use crate::theme::{ACCENT, BG, TEXT, TEXT_MUTED};
use crate::top_nav_actions::actions;
use crate::window_buttons::left_room;

pub fn top_nav(noctura: &Noctura, solid: bool, window: &Window, cx: &mut Context<Noctura>) -> Div {
    // Fără butoanele macOS, logo-ul se aliniază cu textul de dedesubt.
    let left = left_room(window, 96., layout::side());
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
        false => bar.child(tabs(tab_of(noctura.screen), cx)),
    };
    bar
        // Distanțierul împinge butoanele la dreapta. Nu folosim `ml_auto()`: în GPUI
        // o margine automată anulează și `gap`-ul, iar logo-ul se lipea de file.
        .child(div().flex_1())
        .child(actions(noctura, window, cx))
}

/// Logo-ul duce înapoi pe Acasă, ca pe orice site.
fn logo(cx: &mut Context<Noctura>) -> Stateful<Div> {
    div()
        .id("logo")
        .flex()
        .items_center()
        .gap(px(8.))
        .text_size(px(24.))
        .font_weight(FontWeight::BOLD)
        .cursor_pointer()
        .on_press(cx.listener(|noctura, _: &ClickEvent, window, cx| {
            noctura.open_tab(Screen::Home, window, cx)
        }))
        .child(app_icon(28.))
        .child("Noctura")
}

fn tabs(current: Screen, cx: &mut Context<Noctura>) -> Div {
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
    cx: &mut Context<Noctura>,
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
        .on_press(cx.listener(move |noctura, _: &ClickEvent, window, cx| {
            noctura.open_tab(screen, window, cx)
        }))
        .child(tr(label))
}

/// Pagina unui rând ține de Acasă, deci fila Acasă rămâne aprinsă.
fn tab_of(screen: Screen) -> Screen {
    match screen {
        Screen::Row => Screen::Home,
        other => other,
    }
}
