//! Scurtăturile care schimbă ecranul (Cmd+, Cmd+F, Cmd+1…5, Cmd+[). Sunt acțiuni
//! ale aplicației, nu ale unui `div`: un `div` le prinde doar când ceva din el are
//! focusul, iar pe Acasă, la pornire, de obicei nu are nimic. Așa merg oriunde,
//! și din meniul „Mergi”. Tastele sunt în `app_keys.rs`.

use gpui::{App, Context, Window};

use crate::app_keys::{
    GoBack, GoHome, GoMovies, GoMyList, GoPhotos, GoSeries, OpenSearch, OpenSettings,
};
use crate::noctura::{Noctura, Screen};

pub fn set_up_screen_keys(cx: &mut App) {
    cx.on_action(|_: &OpenSettings, cx| jump(cx, Screen::Settings));
    cx.on_action(|_: &OpenSearch, cx| jump(cx, Screen::Search));
    cx.on_action(|_: &GoHome, cx| jump(cx, Screen::Home));
    cx.on_action(|_: &GoMovies, cx| jump(cx, Screen::Movies));
    cx.on_action(|_: &GoSeries, cx| jump(cx, Screen::Series));
    cx.on_action(|_: &GoPhotos, cx| jump(cx, Screen::Photos));
    cx.on_action(|_: &GoMyList, cx| jump(cx, Screen::MyList));
    cx.on_action(|_: &GoBack, cx| on_noctura(cx, back));
}

fn jump(cx: &mut App, screen: Screen) {
    on_noctura(cx, move |noctura, window, cx| {
        // Cât timp rulează configurarea de la prima pornire, ecranele nu sunt gata.
        // Pe ecranul deschis, Cmd+1…3 îl reîmprospătează, ca un clic pe filă.
        let tab = matches!(screen, Screen::Home | Screen::Movies | Screen::Series);
        if noctura.screen != Screen::Setup && (tab || noctura.screen != screen) {
            noctura.open_tab(screen, window, cx);
        }
    });
}

fn back(noctura: &mut Noctura, window: &mut Window, cx: &mut Context<Noctura>) {
    if noctura.screen != Screen::Setup {
        noctura.go_back(window, cx);
    }
}

/// Fereastra aplicației e una singură, cu `Noctura` la rădăcină. Acțiunea vine
/// chiar din fereastră (tasta sau meniul), care e ocupată cât o împarte; de aceea
/// schimbarea se face imediat după, cu `defer`, altfel `update` n-ar găsi fereastra.
fn on_noctura(
    cx: &mut App,
    act: impl FnOnce(&mut Noctura, &mut Window, &mut Context<Noctura>) + 'static,
) {
    let window = cx.active_window().or_else(|| cx.windows().first().copied());
    let Some(window) = window.and_then(|window| window.downcast::<Noctura>()) else {
        return;
    };
    cx.defer(move |cx| {
        let _ = window.update(cx, act);
    });
}
