//! Butoanele din dreapta meniului de sus: căutare, descărcări active, starea
//! protecției IP (punctul turcoaz sau galben, ca în player) și profilul. Trei dintre ele deschid un
//! meniu derulant; separate de `top_nav.rs`, ca meniul să rămână scurt.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, Stateful, Styled, Window, div, px,
};

use crate::downloads_words::active_count;
use crate::focus_press::OnPress;
use crate::layout;
use crate::nav_menu::{NavMenu, menu_backdrop, menu_panel};
use crate::player_shield::shield;
use crate::swell::{Screen, Swell};
use crate::top_nav_buttons::{count_badge, profile, round_button, shield_dot};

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
        .child(with_menu(
            NavMenu::Profile,
            profile(swell.viewers.all.now()),
            swell,
            window,
            cx,
        ));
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
