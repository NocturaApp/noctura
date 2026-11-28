//! Punctul de pornire al aplicației Swell: deschide fereastra principală cu ecranul
//! Acasă (sau cu configurarea, la prima pornire). Restul aplicației (torrent, stream, bibliotecă) se leagă aici pe rând.

mod addon_search;
mod addons_disk;
mod anim;
mod archive;
mod archive_chapters;
#[cfg(test)]
mod archive_chapters_tests;
mod archive_meta;
#[cfg(test)]
mod archive_meta_tests;
mod archive_picks;
mod archive_text;
mod archive_video;
mod assets;
mod cache_dir;
#[cfg(test)]
mod cache_dir_tests;
mod card;
mod card_parts;
mod builtin_sources;
#[cfg(test)]
mod builtin_sources_tests;
mod catalog;
mod chip;
mod cinemeta;
mod cinemeta_enrich;
mod cinemeta_match;
mod controls;
mod details;
mod details_body;
mod details_buttons;
mod details_episode;
mod details_facts;
mod details_header;
mod details_similar;
mod details_streams;
mod details_toggle;
mod details_versions;
mod disk_json;
mod downloads_words;
#[cfg(test)]
mod downloads_words_tests;
mod episode_ref;
mod focus_move;
mod focus_nav;
mod focus_pick;
mod focus_press;
mod focus_ring;
mod focus_scroll;
mod focus_state;
mod found_addon_cards;
mod found_cards;
mod gamepad;
mod gamepad_map;
mod gamepad_repeat;
mod grid;
mod hero;
mod hero_buttons;
mod hero_pick;
#[cfg(test)]
mod hero_pick_tests;
mod history;
mod history_shelf;
mod home;
mod home_disk;
mod home_rows;
#[cfg(test)]
mod home_rows_tests;
mod icon;
mod keep;
mod lang;
mod lang_en;
mod layout;
#[cfg(target_os = "macos")]
mod mac_titlebar;
mod menu_downloads;
mod menu_downloads_cache;
mod menu_language;
mod menu_pages;
mod menu_profile;
mod menu_protection;
#[cfg(test)]
mod menu_protection_tests;
mod menu_protection_words;
mod movie_genres;
#[cfg(test)]
mod movie_genres_tests;
mod movies;
mod movies_addons;
mod movies_disk;
mod movies_list;
mod my_list;
mod my_list_disk;
mod my_list_form;
#[cfg(test)]
mod my_list_tests;
mod nav_menu;
mod net_state;
mod next_up;
mod overlay;
mod page;
mod photo_full;
mod photo_full_fetch;
mod photos;
mod photos_albums;
mod photos_chips;
mod photos_files;
mod photos_grid;
mod photos_header;
mod photos_lightbox;
mod photos_lightbox_parts;
mod photos_meta;
#[cfg(test)]
mod photos_meta_tests;
mod photos_picture;
mod photos_rights;
mod photos_web;
mod photos_words;
mod pick;
mod pick_filter;
mod pick_group;
mod pick_score;
mod pick_text;
#[cfg(test)]
mod pick_tests;
#[cfg(test)]
mod pick_text_tests;
mod player;
mod player_buffer;
mod player_buttons;
mod player_controls;
mod player_hud;
mod player_idle;
mod player_mpv;
mod player_mpv_ffi;
mod player_mpv_frame;
mod player_mpv_props;
mod player_mpv_subs;
mod player_next;
mod player_notice;
mod player_progress;
mod player_screen;
mod player_shield;
mod player_sound;
mod player_stats;
mod player_subs;
mod player_stats_values;
mod player_top;
mod player_video;
mod player_volume;
mod prefs;
mod prefs_file;
mod prefs_saved;
mod prefs_sync;
mod row;
mod search;
mod search_bar;
mod search_empty;
mod search_hints;
mod search_results;
mod series;
mod series_body;
mod series_buttons;
mod series_card;
mod series_chapters;
mod series_dialog;
mod series_header;
mod series_list;
mod series_next;
mod series_note;
mod series_show;
#[cfg(test)]
mod series_show_tests;
mod series_thumb;
mod series_words;
mod settings;
mod settings_addon_check;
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
mod setup_language;
mod setup_limit;
mod setup_nav;
mod setup_network;
mod setup_network_extra;
mod setup_parts;
mod setup_sources;
mod setup_storage;
mod setup_summary;
mod setup_welcome;
mod stremio_cache;
mod stremio_meta;
mod subs_fetch;
mod subs_pick;
#[cfg(test)]
mod subs_pick_tests;
mod subs_state;
mod swell;
mod swell_addon_meta;
mod swell_addons;
mod swell_addons_refresh;
mod swell_addons_remove;
mod swell_cache;
mod swell_chosen;
mod swell_details;
mod swell_downloads;
mod swell_dev;
mod swell_dev_addon;
mod swell_dev_details;
mod swell_dev_downloads;
mod swell_dev_extra;
mod swell_dev_list;
mod swell_dev_movies;
mod swell_dev_photos;
mod swell_dev_photos_log;
mod swell_dev_remove;
mod swell_dev_seek;
mod swell_dev_series;
mod swell_dev_log;
mod swell_history;
mod swell_hero;
mod swell_home;
mod swell_home_search;
mod swell_meta;
mod swell_movies;
mod swell_movies_search;
mod swell_movie;
mod swell_movie_addon;
mod swell_nav;
mod swell_net;
mod swell_next;
mod swell_next_prefetch;
mod swell_next_start;
mod swell_pad;
mod swell_photo_open;
mod swell_photos;
mod swell_photos_album;
mod swell_pick;
mod swell_play_details;
mod swell_player;
mod swell_race;
mod swell_render;
mod swell_series;
mod swell_series_links;
mod swell_series_play;
mod swell_search;
mod swell_streams;
mod swell_subs;
mod swell_subs_wait;
mod swell_shelves;
mod swell_speeds;
mod swell_thumbs;
mod swell_versions;
mod text_input;
mod theme;
mod thumbs;
mod thumbs_fetch;
mod title_meta;
mod top_nav;
mod top_nav_actions;
mod versions;
mod versions_ask;
mod watched;
mod web;
mod web_meta;
mod web_search;

use gpui::{
    App, AppContext, Application, Bounds, KeyBinding, Menu, MenuItem, Pixels, Size,
    TitlebarOptions, WindowBounds, WindowOptions, actions, point, px, size,
};

// Acțiunile globale, din meniu sau de la tastatură: Cmd+Q închide aplicația, iar
// Ctrl+Cmd+F intră sau iese din ecran complet, ca în orice aplicație de Mac.
actions!(swell, [Quit, ToggleFullScreen]);

fn main() {
    // Limba aleasă data trecută, înainte să se deseneze primul text.
    lang::load();
    Application::new()
        .with_assets(assets::Assets::new())
        .run(|cx: &mut App| {
            cx.on_action(|_: &Quit, cx| cx.quit());
            cx.on_action(|_: &ToggleFullScreen, cx| toggle_fullscreen(cx));
            cx.bind_keys([
                KeyBinding::new("cmd-q", Quit, None),
                KeyBinding::new("ctrl-cmd-f", ToggleFullScreen, None),
            ]);
            cx.set_menus(vec![
                Menu {
                    name: "Swell".into(),
                    items: vec![MenuItem::action("Ieși din Swell", Quit)],
                },
                Menu {
                    name: "Fereastră".into(),
                    items: vec![MenuItem::action("Ecran complet", ToggleFullScreen)],
                },
            ]);

            // Pe Windows și Linux aplicația se închide odată cu ultima fereastră.
            cx.on_window_closed(|cx| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();

            cx.open_window(window_options(cx), |window, cx| {
                #[cfg(target_os = "macos")]
                mac_titlebar::make_titlebar_taller(window);
                let swell = cx.new(|cx| swell::Swell::new(window, cx));
                swell.update(cx, |swell, cx| {
                    swell.play_from_env(window, cx);
                    swell.search_from_env(window, cx);
                    swell.details_from_env(window, cx);
                    swell.series_from_env(window, cx);
                    swell.addon_from_env(window, cx);
                    swell.log_list_from_env();
                    swell.remove_from_env(cx);
                    swell.photos_from_env(window, cx);
                    swell.movies_from_env(window, cx);
                    swell.downloads_from_env(window, cx);
                });
                swell
            })
            .expect("fereastra principală nu s-a putut deschide");
            cx.activate(true);
        });
}

fn toggle_fullscreen(cx: &mut App) {
    if let Some(window) = cx.active_window() {
        let _ = window.update(cx, |_, window, _| window.toggle_fullscreen());
    }
}

/// Fereastra are bara de titlu transparentă, ca imaginea mare de pe Acasă să
/// ajungă până sus, ca pe Netflix. Butoanele macOS stau în dreptul meniului.
fn window_options(cx: &App) -> WindowOptions {
    let bounds = Bounds::centered(None, start_size(), cx);
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        // Cât un telefon mic ținut pe orizontală; pe telefon aplicația merge doar așa.
        window_min_size: Some(size(px(640.), px(360.))),
        titlebar: Some(TitlebarOptions {
            title: Some("Swell".into()),
            appears_transparent: true,
            traffic_light_position: Some(point(px(20.), px(30.))),
        }),
        ..Default::default()
    }
}

/// Mărimea ferestrei la pornire. `SWELL_WINDOW=844x390` o pornește cât un
/// telefon pe orizontală, ca aspectul lui să poată fi verificat repede.
fn start_size() -> Size<Pixels> {
    let wanted = std::env::var("SWELL_WINDOW").unwrap_or_default();
    match wanted.split_once('x') {
        Some((w, h)) => match (w.parse::<f32>(), h.parse::<f32>()) {
            (Ok(w), Ok(h)) => size(px(w), px(h)),
            _ => size(px(1440.), px(900.)),
        },
        None => size(px(1440.), px(900.)),
    }
}
