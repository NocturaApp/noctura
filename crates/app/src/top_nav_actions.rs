//! Butoanele din dreapta meniului de sus: versiunea nouă, dacă există, căutare, descărcări active, starea
//! protecției IP (punctul turcoaz sau galben, ca în player) și profilul. Trei dintre ele deschid un
//! meniu derulant; separate de `top_nav.rs`, ca meniul să rămână scurt.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, Stateful, Styled, Window, div, px,
};

use crate::downloads_words::active_count;
use crate::focus_press::OnPress;
use crate::layout;
use crate::nav_menu::{NavMenu, menu_backdrop, menu_panel};
use crate::noctura::{Noctura, Screen};
use crate::player_shield::shield;
use crate::top_nav_buttons::{count_badge, profile, round_button, shield_dot};
use crate::top_nav_update::update_pill;

pub fn actions(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let search = round_button("search").id("search").on_press(
        cx.listener(|noctura, _: &ClickEvent, window, cx| noctura.go(Screen::Search, window, cx)),
    );
    // Bulina apare doar cât lucrează ceva; cele pe pauză nu se numără.
    let downloads = match active_count(&noctura.downloads()) {
        0 => round_button("download"),
        count => round_button("download").child(count_badge(count)),
    };
    let protection = round_button("shield").child(shield_dot(shield(noctura)));
    let mut el = div().flex().items_center().gap(px(6.));
    if let Some(version) = &noctura.new_version {
        el = el.child(update_pill(version, cx));
    }
    let el = el
        .child(search)
        .child(with_menu(
            NavMenu::Downloads,
            downloads,
            noctura,
            window,
            cx,
        ))
        .child(with_menu(
            NavMenu::Protection,
            protection,
            noctura,
            window,
            cx,
        ))
        .child(with_menu(
            NavMenu::Profile,
            profile(noctura.viewers.all.now()),
            noctura,
            window,
            cx,
        ));
    // Când filele nu mai încap, butonul cu trei linii le arată într-un meniu.
    match layout::compact() {
        true => el.child(with_menu(
            NavMenu::Pages,
            round_button("menu"),
            noctura,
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
    noctura: &Noctura,
    window: &Window,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let el = button
        .id(menu.id())
        .on_press(cx.listener(move |noctura, _: &ClickEvent, _, cx| noctura.open_menu(menu, cx)));
    // Lista limbilor stă tot sub butonul profilului, deci contează butonul meniului.
    match noctura.menu {
        Some(shown) if shown.button() == menu => el
            .child(menu_backdrop(window, cx))
            .child(menu_panel(shown, noctura, cx)),
        _ => el,
    }
}
