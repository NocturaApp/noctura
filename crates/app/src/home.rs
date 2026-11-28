//! Ecranul Acasă: imaginea mare cu titlul recomandat, apoi „Continuă vizionarea”
//! și rândurile pe categorii. Rândurile urcă 150 px peste imagine, ca în design,
//! și apar pe rând, de sus în jos, când se deschide ecranul.

use gpui::{
    Context, Div, ParentElement, Stateful, StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::anim::fade_up_after;
use crate::focus_scroll::scroll_area;
use crate::hero::hero;
use crate::noctura::Noctura;
use crate::row::row;
use crate::top_nav::top_nav;

pub fn home_screen(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Stateful<Div> {
    // Fără imagine mare (încă n-am găsit un titlu cu poză mare), rândurile stau sub meniu.
    let lift = match noctura.featured {
        Some(_) => crate::layout::pick(-150., -40.),
        None => 0.,
    };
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

    let area = scroll_area("home").size_full().overflow_y_scroll();
    let Some(featured) = &noctura.featured else {
        return area.child(top_nav(noctura, false, window, cx)).child(rows);
    };
    // Meniul stă peste imagine și se derulează odată cu ea, ca pe Netflix.
    let nav = div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .child(top_nav(noctura, false, window, cx));
    area.child(hero(featured, noctura.visit, nav, cx))
        .child(rows)
}
