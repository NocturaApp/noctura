//! Ecranul Acasă: imaginea mare cu titlul recomandat, apoi „Continuă vizionarea”
//! și rândurile pe categorii. Rândurile urcă 150 px peste imagine, ca în design,
//! și apar pe rând, de sus în jos, când se deschide ecranul.

use gpui::{
    Context, Div, ParentElement, Stateful, StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::anim::fade_up_after;
use crate::focus_scroll::scroll_area;
use crate::hero::hero;
use crate::row::row;
use crate::swell::Swell;
use crate::top_nav::top_nav;

pub fn home_screen(swell: &Swell, window: &Window, cx: &mut Context<Swell>) -> Stateful<Div> {
    let mut rows = div()
        .relative()
        .mt(px(crate::layout::pick(-150., -40.)))
        .flex()
        .flex_col()
        .gap(px(8.))
        .pb(px(64.));
    for (index, shelf) in swell.shelves.iter().enumerate() {
        let delay = 120 + 90 * index as u64;
        let one = div().child(row(index, shelf, cx));
        rows = rows.child(fade_up_after(
            ("home-row", swell.visit * 100 + index),
            delay,
            one,
        ));
    }

    // Meniul stă peste imagine și se derulează odată cu ea, ca pe Netflix.
    let nav = div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .child(top_nav(swell, false, window, cx));
    scroll_area("home")
        .size_full()
        .overflow_y_scroll()
        .child(hero(&swell.featured, swell.visit, nav, cx))
        .child(rows)
}
