//! Meniul aplicației din bara de sus a Mac-ului: Noctura, Mergi și Fereastră, cu
//! scurtăturile din `app_keys.rs` scrise lângă fiecare rând. Stă separat de
//! `main.rs`, ca pornirea aplicației să se citească fără detaliile meniului.

use gpui::{App, Menu, MenuItem};

use crate::app_keys::{
    CloseWindow, GoBack, GoHome, GoMovies, GoMyList, GoPhotos, GoSeries, Hide, HideOthers,
    Minimize, OpenSearch, OpenSettings, Quit, ShowAll, ToggleFullScreen, Zoom, set_up_keys,
};
use crate::lang::tr;
use crate::noctura_shortcuts::set_up_screen_keys;

/// Leagă scurtăturile și pune meniul în bara de sus. Numele sunt în limba
/// aleasă la pornire; după o schimbare de limbă, meniul se traduce la repornire.
pub fn set_up_menus(cx: &mut App) {
    set_up_keys(cx);
    set_up_screen_keys(cx);
    let noctura = vec![
        MenuItem::action(tr("Setări…"), OpenSettings),
        MenuItem::separator(),
        MenuItem::action(tr("Ascunde Noctura"), Hide),
        MenuItem::action(tr("Ascunde celelalte"), HideOthers),
        MenuItem::action(tr("Arată tot"), ShowAll),
        MenuItem::separator(),
        MenuItem::action(tr("Ieși din Noctura"), Quit),
    ];
    let go = vec![
        MenuItem::action(tr("Acasă"), GoHome),
        MenuItem::action(tr("Filme"), GoMovies),
        MenuItem::action(tr("Seriale"), GoSeries),
        MenuItem::action(tr("Poze"), GoPhotos),
        MenuItem::action(tr("Lista mea"), GoMyList),
        MenuItem::separator(),
        MenuItem::action(tr("Caută"), OpenSearch),
        MenuItem::action(tr("Înapoi"), GoBack),
    ];
    let window = vec![
        MenuItem::action(tr("Minimizează"), Minimize),
        MenuItem::action(tr("Zoom"), Zoom),
        MenuItem::action(tr("Ecran complet"), ToggleFullScreen),
        MenuItem::separator(),
        MenuItem::action(tr("Închide fereastra"), CloseWindow),
    ];
    cx.set_menus(vec![
        Menu {
            name: "Noctura".into(),
            items: noctura,
        },
        Menu {
            name: tr("Mergi").into(),
            items: go,
        },
        Menu {
            name: tr("Fereastră").into(),
            items: window,
        },
    ]);
}
