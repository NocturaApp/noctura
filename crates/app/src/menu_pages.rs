//! Meniul cu ecranele aplicației, pentru ferestrele înguste (de pildă un
//! telefon pe orizontală). Acolo filele „Acasă, Filme, Seriale…” nu mai încap
//! în bara de sus și se mută aici, sub butonul cu trei linii.

use gpui::{Context, Div, ParentElement};

use crate::nav_menu::{menu_item, panel};
use crate::noctura::{Noctura, Screen};

pub fn pages_panel(cx: &mut Context<Noctura>) -> Div {
    panel(220.)
        .child(menu_item(
            "Acasă",
            |s, w, cx| s.open_tab(Screen::Home, w, cx),
            cx,
        ))
        .child(menu_item(
            "Filme",
            |s, w, cx| s.open_tab(Screen::Movies, w, cx),
            cx,
        ))
        .child(menu_item(
            "Seriale",
            |s, w, cx| s.open_tab(Screen::Series, w, cx),
            cx,
        ))
        .child(menu_item(
            "Poze",
            |s, w, cx| s.open_tab(Screen::Photos, w, cx),
            cx,
        ))
        .child(menu_item(
            "Lista mea",
            |s, w, cx| s.open_tab(Screen::MyList, w, cx),
            cx,
        ))
}
