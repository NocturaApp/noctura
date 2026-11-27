//! Punctul de pornire al aplicației Swell: deschide fereastra principală cu ecranul
//! Acasă. Restul aplicației (torrent, stream, bibliotecă) se leagă aici pe rând.

mod assets;
mod card;
mod card_parts;
mod catalog;
mod demo;
mod demo_details;
mod demo_related;
mod details;
mod details_body;
mod details_buttons;
mod details_header;
mod details_similar;
mod details_version_list;
mod details_versions;
mod hero;
mod hero_buttons;
mod home;
mod icon;
mod menu_downloads;
mod menu_profile;
mod menu_protection;
mod nav_menu;
mod overlay;
mod row;
mod theme;
mod top_nav;
mod top_nav_actions;

use gpui::{
    App, AppContext, Application, Bounds, KeyBinding, Menu, MenuItem, TitlebarOptions,
    WindowBounds, WindowOptions, actions, point, px, size,
};

// Singura acțiune globală deocamdată: Cmd+Q pe macOS, din meniu sau tastatură.
actions!(swell, [Quit]);

fn main() {
    Application::new()
        .with_assets(assets::Assets::new())
        .run(|cx: &mut App| {
            cx.on_action(|_: &Quit, cx| cx.quit());
            cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);
            cx.set_menus(vec![Menu {
                name: "Swell".into(),
                items: vec![MenuItem::action("Ieși din Swell", Quit)],
            }]);

            // Pe Windows și Linux aplicația se închide odată cu ultima fereastră.
            cx.on_window_closed(|cx| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();

            cx.open_window(window_options(cx), |_, cx| cx.new(home::Home::new))
                .expect("fereastra principală nu s-a putut deschide");
            cx.activate(true);
        });
}

/// Fereastra are bara de titlu transparentă, ca imaginea mare de pe Acasă să
/// ajungă până sus, ca pe Netflix. Butoanele macOS stau în dreptul meniului.
fn window_options(cx: &App) -> WindowOptions {
    let bounds = Bounds::centered(None, size(px(1440.), px(900.)), cx);
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(960.), px(600.))),
        titlebar: Some(TitlebarOptions {
            title: Some("Swell".into()),
            appears_transparent: true,
            traffic_light_position: Some(point(px(20.), px(30.))),
        }),
        ..Default::default()
    }
}
