//! Ecranul Acasă: imaginea mare cu titlul recomandat, apoi „Continuă vizionarea”
//! și rândurile pe categorii. Rândurile urcă 150 px peste imagine, ca în design.
//! Tot aici stă fereastra de detalii a titlului deschis, dacă este una.

use gpui::{
    AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    Render, StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::catalog::{Featured, Shelf};
use crate::demo;
use crate::details::{DetailsState, details_layer};
use crate::hero::hero;
use crate::row::row;
use crate::theme::{BG, TEXT};
use crate::top_nav::TopNav;

pub struct Home {
    featured: Featured,
    shelves: Vec<Shelf>,
    top_nav: Entity<TopNav>,
    details: Option<DetailsState>,
    /// Fereastra de detalii ia focusul, ca Escape s-o închidă.
    details_focus: FocusHandle,
}

impl Home {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut shelves = vec![demo::continue_watching()];
        shelves.extend(demo::shelves());
        Home {
            featured: demo::featured(),
            shelves,
            top_nav: cx.new(|_| TopNav::new()),
            details: None,
            details_focus: cx.focus_handle(),
        }
    }

    pub fn open_details(
        &mut self,
        name: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.details = Some(DetailsState::new(name));
        window.focus(&self.details_focus);
        cx.notify();
    }

    pub fn close_details(&mut self, cx: &mut Context<Self>) {
        self.details = None;
        cx.notify();
    }

    /// Schimbă ceva în fereastra de detalii deschisă (un buton apăsat) și redesenează.
    pub fn change_details(&mut self, change: fn(&mut DetailsState), cx: &mut Context<Self>) {
        if let Some(state) = self.details.as_mut() {
            change(state);
            cx.notify();
        }
    }

    pub fn pick_version(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(state) = self.details.as_mut() {
            state.picked = index;
            cx.notify();
        }
    }
}

impl Render for Home {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut rows = div()
            .relative()
            .mt(px(-150.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .pb(px(64.));
        for (index, shelf) in self.shelves.iter().enumerate() {
            rows = rows.child(row(index, shelf, cx));
        }

        let page = div()
            .id("home")
            .size_full()
            .overflow_y_scroll()
            .bg(rgb(BG))
            .text_color(rgb(TEXT))
            .child(hero(&self.featured, self.top_nav.clone(), cx))
            .child(rows);
        match &self.details {
            Some(state) => page.child(details_layer(state, &self.details_focus, window, cx)),
            None => page,
        }
    }
}
