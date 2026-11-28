//! Punctul de pornire al aplicației Swell: deschide fereastra principală cu ecranul
//! Acasă (sau cu configurarea, la prima pornire). Restul aplicației (torrent, stream, bibliotecă) se leagă aici pe rând.

mod anim;
mod assets;
mod card;
mod card_parts;
mod catalog;
mod chip;
mod controls;
mod demo;
mod demo_details;
mod demo_library;
mod demo_related;
mod demo_sources;
mod details;
mod details_body;
mod details_buttons;
mod details_header;
mod details_similar;
mod details_version_list;
mod details_versions;
mod grid;
mod hero;
mod hero_buttons;
mod home;
mod icon;
mod lang;
mod lang_en;
mod menu_downloads;
mod menu_language;
mod menu_profile;
mod menu_protection;
mod movies;
mod my_list;
mod nav_menu;
mod overlay;
mod page;
mod photos;
mod photos_data;
mod photos_grid;
mod photos_header;
mod photos_lightbox;
mod photos_lightbox_parts;
mod prefs;
mod row;
mod search;
mod search_bar;
mod search_empty;
mod search_hints;
mod search_match;
mod search_results;
mod series;
mod series_body;
mod series_buttons;
mod series_card;
mod series_chapters;
mod series_data;
mod series_dialog;
mod series_header;
mod settings;
mod settings_advanced;
mod settings_connection;
mod settings_encryption;
mod settings_folder;
mod settings_mode_details;
mod settings_parts;
mod settings_picker;
mod settings_privacy;
mod settings_source_add;
mod settings_source_list;
mod settings_source_parts;
mod settings_sources;
mod settings_storage;
mod settings_tabs;
mod settings_toggles;
mod settings_usage;
mod setup;
mod setup_backdrop;
mod setup_buttons;
mod setup_limit;
mod setup_nav;
mod setup_network;
mod setup_network_extra;
mod setup_parts;
mod setup_sources;
mod setup_storage;
mod setup_summary;
mod setup_welcome;
mod swell;
mod swell_details;
mod swell_render;
mod text_input;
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
    // Limba aleasă data trecută, înainte să se deseneze primul text.
    lang::load();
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

            cx.open_window(window_options(cx), |_, cx| cx.new(swell::Swell::new))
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
