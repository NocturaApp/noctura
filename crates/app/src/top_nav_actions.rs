//! Butoanele din dreapta meniului de sus: căutare, descărcări active, starea
//! protecției IP (punctul turcoaz sau galben, ca în player) și profilul. Trei dintre ele deschid un
//! meniu derulant; separate de `top_nav.rs`, ca meniul să rămână scurt.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled,
    Window, div, px, rgb,
};

use crate::downloads_words::active_count;
use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::layout;
use crate::nav_menu::{NavMenu, menu_backdrop, menu_panel};
use crate::player_shield::{Shield, shield};
use crate::swell::{Screen, Swell};
use crate::theme::{ACCENT, BG, SAFE, TEXT, WARN};

pub fn actions(swell: &Swell, window: &Window, cx: &mut Context<Swell>) -> Div {
    let search = round_button("search").id("search").on_press(
        cx.listener(|swell, _: &ClickEvent, window, cx| swell.go(Screen::Search, window, cx)),
    );
    // Bulina apare doar cât lucrează ceva; cele pe pauză nu se numără.
    let downloads = match active_count(&swell.downloads()) {
        0 => round_button("download"),
        count => round_button("download").child(count_badge(count)),
    };
    let protection = round_button("shield").child(shield_dot(shield(swell)));
    let el = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(search)
        .child(with_menu(NavMenu::Downloads, downloads, swell, window, cx))
        .child(with_menu(
            NavMenu::Protection,
            protection,
            swell,
            window,
            cx,
        ))
        .child(with_menu(NavMenu::Profile, profile(), swell, window, cx));
    // Când filele nu mai încap, butonul cu trei linii le arată într-un meniu.
    match layout::compact() {
        true => el.child(with_menu(
            NavMenu::Pages,
            round_button("menu"),
            swell,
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
    swell: &Swell,
    window: &Window,
    cx: &mut Context<Swell>,
) -> Stateful<Div> {
    let el = button
        .id(menu.id())
        .on_press(cx.listener(move |swell, _: &ClickEvent, _, cx| swell.open_menu(menu, cx)));
    // Lista limbilor stă tot sub butonul profilului, deci contează butonul meniului.
    match swell.menu {
        Some(shown) if shown.button() == menu => el
            .child(menu_backdrop(window, cx))
            .child(menu_panel(shown, swell, cx)),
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

fn count_badge(count: usize) -> Div {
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

/// Turcoaz doar când VPN-ul sau proxy-ul chiar merg acum; altfel galben.
fn shield_dot(now: Shield) -> Div {
    let color = match now {
        Shield::Protected => SAFE,
        _ => WARN,
    };
    div()
        .absolute()
        .top(px(9.))
        .right(px(9.))
        .size(px(9.))
        .rounded_full()
        .bg(rgb(color))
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
