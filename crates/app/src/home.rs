//! Ecranul Acasă: imaginea mare cu titlul recomandat, apoi „Continuă vizionarea”
//! și rândurile pe categorii. Rândurile urcă 150 px peste imagine, ca în design.

use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement,
    Styled, Window, div, px, rgb,
};

use crate::catalog::{Featured, Shelf};
use crate::demo;
use crate::hero::hero;
use crate::row::row;
use crate::theme::{BG, TEXT};

pub struct Home {
    featured: Featured,
    shelves: Vec<Shelf>,
}

impl Home {
    pub fn new() -> Self {
        let mut shelves = vec![demo::continue_watching()];
        shelves.extend(demo::shelves());
        Home {
            featured: demo::featured(),
            shelves,
        }
    }
}

impl Render for Home {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let mut rows = div()
            .relative()
            .mt(px(-150.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .pb(px(64.));
        for (index, shelf) in self.shelves.iter().enumerate() {
            rows = rows.child(row(index, shelf));
        }

        div()
            .id("home")
            .size_full()
            .overflow_y_scroll()
            .bg(rgb(BG))
            .text_color(rgb(TEXT))
            .child(hero(&self.featured))
            .child(rows)
    }
}
