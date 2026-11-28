//! Butoanele din dreapta meniului de sus: căutare, descărcări active, starea
//! protecției IP (punctul turcoaz) și profilul. Trei dintre ele deschid un
//! meniu derulant; separate de `top_nav.rs`, ca meniul să rămână scurt.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled,
    Window, div, px, rgb,
};

use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::layout;
use crate::nav_menu::{NavMenu, menu_backdrop, menu_panel};
use crate::swell::{Screen, Swell};
use crate::theme::{ACCENT, BG, SAFE, TEXT};

pub fn actions(open: Option<NavMenu>, window: &Window, cx: &mut Context<Swell>) -> Div {
    let search = round_button("search").id("search").on_press(
        cx.listener(|swell, _: &ClickEvent, window, cx| swell.go(Screen::Search, window, cx)),
    );
    let downloads = round_button("download").child(count_badge(2));
    let protection = round_button("shield").child(safe_dot());
    let el = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(search)
        .child(with_menu(NavMenu::Downloads, downloads, open, window, cx))
        .child(with_menu(NavMenu::Protection, protection, open, window, cx))
        .child(with_menu(NavMenu::Profile, profile(), open, window, cx));
    // Când filele nu mai încap, butonul cu trei linii le arată într-un meniu.
    match layout::compact() {
        true => el.child(with_menu(
            NavMenu::Pages,
            round_button("menu"),
            open,
            window,
            cx,
        )),
        false => el,
    }
}

/// Leagă un buton de meniul lui: click îl deschide, iar cât e deschis îl
/// desenăm ca fiu al butonului, ca să se alinieze sub el.
fn with_menu(
    menu: NavMenu,
    button: Div,
    open: Option<NavMenu>,
    window: &Window,
    cx: &mut Context<Swell>,
) -> Stateful<Div> {
    let el = button
        .id(menu.id())
        .on_press(cx.listener(move |swell, _: &ClickEvent, _, cx| swell.open_menu(menu, cx)));
    // Lista limbilor stă tot sub butonul profilului, deci contează butonul meniului.
    match open {
        Some(shown) if shown.button() == menu => el
            .child(menu_backdrop(window, cx))
            .child(menu_panel(shown, cx)),
        _ => el,
    }
}

/// Buton rotund de 44 px, destul de mare ca să fie ușor de nimerit.
fn round_button(name: &str) -> Div {
    div()
        .relative()
        .size(px(44.))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x252D42)))
        .child(icon(name, 22., TEXT))
}

fn count_badge(count: u32) -> Div {
    div()
        .absolute()
        .top(px(6.))
        .right(px(6.))
        .min_w(px(16.))
        .h(px(16.))
        .rounded_full()
        .bg(rgb(ACCENT))
        .text_color(rgb(0x1A0D08))
        .text_size(px(11.))
        .font_weight(FontWeight::BOLD)
        .flex()
        .items_center()
        .justify_center()
        .child(count.to_string())
}

/// Punctul turcoaz: IP-ul e protejat (VPN sau proxy activ).
fn safe_dot() -> Div {
    div()
        .absolute()
        .top(px(9.))
        .right(px(9.))
        .size(px(9.))
        .rounded_full()
        .bg(rgb(SAFE))
        .border_2()
        .border_color(rgb(BG))
}

fn profile() -> Div {
    let avatar = div()
        .size(px(34.))
        .rounded(px(8.))
        .bg(rgb(0x3B5BA9))
        .flex()
        .items_center()
        .justify_center()
        .font_weight(FontWeight::BOLD)
        .child("S");
    div()
        .relative()
        .h(px(44.))
        .flex()
        .items_center()
        .gap(px(6.))
        .pl(px(6.))
        .cursor_pointer()
        .child(avatar)
        .child(icon("chevron-down", 14., TEXT))
}
