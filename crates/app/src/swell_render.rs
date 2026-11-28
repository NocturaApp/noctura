//! Desenează ecranul deschis și, deasupra lui, fereastra de detalii a unui
//! titlu. Ecranul nou apare estompat și urcă puțin, la fiecare schimbare de ecran.

use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, rgb};

use crate::details::details_layer;
use crate::home::home_screen;
use crate::movies::movies_screen;
use crate::my_list::my_list_screen;
use crate::page::page;
use crate::photos::photos_screen;
use crate::search::search_screen;
use crate::series::series_screen;
use crate::settings::settings_screen;
use crate::setup::setup_screen;
use crate::swell::{Screen, Swell};
use crate::theme::{BG, TEXT};

impl Render for Swell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let screen =
            match self.screen {
                Screen::Setup => setup_screen(self, window, cx).into_any_element(),
                Screen::Home => home_screen(self, window, cx).into_any_element(),
                Screen::Movies => {
                    page("movies", self, movies_screen(self, cx), window, cx).into_any_element()
                }
                Screen::Series => page("series", self, series_screen(self, window, cx), window, cx)
                    .into_any_element(),
                Screen::Photos => page("photos", self, photos_screen(self, window, cx), window, cx)
                    .into_any_element(),
                Screen::MyList => {
                    page("my-list", self, my_list_screen(self, cx), window, cx).into_any_element()
                }
                Screen::Search => page("search", self, search_screen(self, window, cx), window, cx)
                    .into_any_element(),
                Screen::Settings => page(
                    "settings",
                    self,
                    settings_screen(self, window, cx),
                    window,
                    cx,
                )
                .into_any_element(),
            };

        let root = div()
            .size_full()
            .bg(rgb(BG))
            .text_color(rgb(TEXT))
            .child(screen);
        match &self.details {
            Some(state) => root.child(details_layer(state, &self.details_focus, window, cx)),
            None => root,
        }
    }
}
