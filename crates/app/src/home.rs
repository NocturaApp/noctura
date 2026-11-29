//! Ecranul Acasă: imaginea mare cu titlul recomandat, apoi „Continuă vizionarea”
//! și rândurile pe categorii. Rândurile urcă 150 px peste imagine, ca în design,
//! și apar pe rând, de sus în jos, când se deschide ecranul. Meniul rămâne sus
//! când derulezi.

use gpui::{
    Context, Div, InteractiveElement, MouseButton, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::anim::fade_up_after;
use crate::focus_scroll::{cover_top, is_scrolled, scroll_area};
use crate::footer::app_footer;
use crate::hero::{hero, rows_overlap};
use crate::noctura::Noctura;
use crate::row::row;
use crate::titlebar_zoom::zoom_on_double_click;
use crate::top_nav::top_nav;

/// Înălțimea meniului de sus (`top_nav.rs`).
pub const TOP_BAR: f32 = 72.;

pub fn home_screen(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Stateful<Div> {
    // Fără imagine mare (încă n-am găsit un titlu cu poză mare), rândurile stau sub meniu.
    let lift = match noctura.featured {
        Some(_) => -rows_overlap(),
        None => 0.,
    };
    // Zona derulabilă se face înaintea rândurilor: ele întreabă cât e derulată.
    let mut area = scroll_area("home").size_full().overflow_y_scroll();
    let mut rows = div()
        .relative()
        .mt(px(lift))
        .flex()
        .flex_col()
        .gap(px(8.))
        .pb(px(64.));
    for (index, shelf) in noctura.shelves.iter().enumerate() {
        let delay = 120 + 90 * index as u64;
        let one = div().child(row(index, shelf, cx));
        rows = rows.child(fade_up_after(
            ("home-row", noctura.visit * 100 + index),
            delay,
            one,
        ));
    }
    rows = rows.child(app_footer());

    area = match &noctura.featured {
        Some(featured) => area.child(hero(featured, noctura.visit, cx)),
        // Fără imagine mare, rândurile încep sub meniu.
        None => area.child(div().h(px(TOP_BAR))),
    };
    // Meniul stă deasupra zonei care se derulează, nu în ea: pe macOS butoanele
    // ferestrei rămân pe loc și, fără bara de sub ele, ar ajunge peste rânduri.
    // Sus e transparent peste imagine, ca pe Netflix; după derulare devine plin.
    let solid = is_scrolled("home");
    cover_top(TOP_BAR);
    // `occlude`: un click pe meniu nu trece prin el la cardul derulat dedesubt
    // (apăsai pe poza de profil și se deschidea un film). Oprește însă și dublul
    // click de pe bara de titlu, deci meniul îl tratează singur.
    let nav = div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .occlude()
        .on_mouse_down(MouseButton::Left, zoom_on_double_click)
        .child(top_nav(noctura, solid, window, cx));
    div()
        .id("home-screen")
        .relative()
        .size_full()
        .child(area.child(rows))
        .child(nav)
}
