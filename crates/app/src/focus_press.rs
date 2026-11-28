//! `on_press`: ca `on_click`, dar butonul se poate alege și apăsa de la
//! tastatură și de la gamepad. Același cod rulează la click, la atingere, la
//! Enter și la butonul A. E o metodă, nu o funcție, ca să înlocuiască
//! `on_click` în același lanț de apeluri, fără să schimbăm forma codului.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, Div, ParentElement, Stateful, StatefulInteractiveElement, Styled, Window,
    canvas,
};

use crate::focus_nav::{Press, remember};

pub trait OnPress {
    fn on_press(self, on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self;
}

impl OnPress for Stateful<Div> {
    /// Pânza invizibilă stă peste tot elementul, deci are exact marginile lui.
    /// `relative` o ține în el; un element `absolute` o ține oricum, iar
    /// `relative` l-ar muta din loc, deci atunci nu-l punem.
    fn on_press(self, on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        let press: Press = Rc::new(on_click);
        let for_mouse = press.clone();
        let mut el = self.on_click(move |event, window, cx| for_mouse(event, window, cx));
        if el.style().position.is_none() {
            el = el.relative();
        }
        let mark = canvas(
            move |bounds, window, _| remember(bounds, press, window),
            |_, _, _, _| {},
        );
        el.child(mark.absolute().top_0().left_0().size_full())
    }
}
