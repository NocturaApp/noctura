//! Ecranul playerului, peste toată fereastra și fără meniul de sus: filmul, iar
//! deasupra lui comenzile, care dispar cât timp filmul rulează și mouse-ul stă,
//! împreună cu cursorul (`player_cursor.rs`).
//! Click pe film: pauză; dublu-click: ecran complet (`player_tap.rs`); rotița peste
//! film: volum (`player_wheel.rs`). Tastele: Space pauză, ←/→ ±10 s, Shift+←/→
//! capitolul de dinainte sau următor (`player_chapters.rs`), ↑/↓ volum ±10%, M mut,
//! S subtitrări, G/H subtitrarea mai devreme/mai târziu, Ctrl+G/Ctrl+H sunetul mai
//! devreme/mai târziu, F ecran complet, Enter sare peste intro, Escape înapoi,
//! Shift+P / Shift+N episodul anterior / următor (`player_previous.rs`); în plus
//! (`player_keys_more.rs`) 0–9 sar la 0–90%, J/L ±10 s, K pauză, „,”/„.” un cadru pe
//! pauză, „[”/„]” viteza, A pista audio.

use gpui::{
    AnimationElement, ClickEvent, Context, Div, InteractiveElement, KeyDownEvent, Keystroke,
    MouseButton, MouseDownEvent, MouseMoveEvent, ParentElement, ScrollWheelEvent, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::anim::fade;
use crate::noctura::Noctura;
use crate::player::PlayerState;
use crate::player_actions::{Offers, player_actions};
use crate::player_audio_delay::audio_key;
use crate::player_controls::bottom_bar;
use crate::player_cursor::cursor_hider;
use crate::player_episodes::episodes_panel;
use crate::player_fill::toggle_fill;
use crate::player_finale::finale_card;
use crate::player_flash::flash_hud;
use crate::player_hud::{audio_delay_hud, chapter_hud, skip_hud, subs_hud, volume_hud};
use crate::player_keys_more::more_keys;
use crate::player_next::next_card;
use crate::player_notice::notice;
use crate::player_picture::picture_panel;
use crate::player_previous::{EpisodeStep, episode_step};
use crate::player_shield::{Shield, shield};
use crate::player_skip::skip_button;
use crate::player_sleep::sleep_panel;
use crate::player_sources_menu::sources_panel;
use crate::player_speed::speed_panel;
use crate::player_spinner::spinner;
use crate::player_stats::stats_panel;
use crate::player_stats_link::connection;
use crate::player_subs_delay::delay_step;
use crate::player_subs_menu::subs_panel;
use crate::player_tap::{Tap, tap, wait_for_second_click};
use crate::player_top::top_bar;
use crate::player_video::picture;
use crate::player_wheel::STEP;
use crate::series_show::Show;
use crate::sleep_timer::Sleep;

pub fn player_screen(
    noctura: &mut Noctura,
    window: &mut Window,
    cx: &mut Context<Noctura>,
) -> AnimationElement<Div> {
    let visit = noctura.visit;
    let live = noctura.torrent_stats();
    let percent = noctura.loading_percent();
    let shield = shield(noctura);
    let link = connection(noctura);
    let show = noctura.series.show.as_ref();
    let sleep = &noctura.sleep;
    let Some(state) = noctura.player.as_mut() else {
        return fade("player-empty", 0, div());
    };
    // Estomparea comenzilor și a mesajului de volum are nevoie de cadre și când
    // filmul stă pe pauză; ne oprim după câteva secunde, ca să nu ardem bateria.
    state.stop_at_end();
    state.keep_screen_awake();
    if state.needs_frames() {
        window.request_animation_frame();
    }
    state.lift_subtitles(state.controls_opacity() > 0.);

    // Detaliile stream-ului se fac aici, unde sunt datele torrentului.
    let stats = match state.stats {
        true => Some(stats_panel(state, live, link, window)),
        false => None,
    };
    let wake = cx.listener(|noctura, _: &MouseMoveEvent, _, cx| {
        if let Some(player) = &mut noctura.player {
            player.wake();
        }
        cx.notify();
    });
    // Pe un ecran tactil nu se mișcă niciun mouse: o atingere trezește comenzile.
    let tap = cx.listener(|noctura, _: &MouseDownEvent, _, cx| {
        if let Some(player) = &mut noctura.player {
            player.wake();
        }
        cx.notify();
    });
    // Ca butoanele din player: fiecare rând din meniul Redare apare doar când are rost.
    let offers = Offers {
        skip: state.skippable().is_some(),
        next: state.next.index.is_some(),
        episodes: state.item.episode.is_some(),
        sources: state.sources.len() > 1,
    };
    let screen = div()
        .id("player")
        .relative()
        .size_full()
        .overflow_hidden()
        .bg(rgb(0x000000))
        .track_focus(&state.focus)
        .on_key_down(cx.listener(on_key))
        .on_mouse_move(wake)
        .on_mouse_down(MouseButton::Left, tap)
        .child(video_layer(state, window, cx))
        .child(notice(state))
        .child(spinner(state, percent))
        .child(controls(state, show, sleep, stats, shield, window, cx))
        .child(volume_hud(state))
        .child(subs_hud(state))
        .children(flash_hud(state))
        .child(skip_hud(state))
        .child(chapter_hud(state))
        .child(audio_delay_hud(state))
        .child(skip_button(state, cx))
        .child(next_card(state, cx))
        .child(finale_card(state, cx))
        .children(cursor_hider(state));
    let screen = player_actions(screen, offers, cx);
    fade(("player-in", visit), 400, div().size_full().child(screen))
}

/// Click pe film: pauză sau pornire, ca în orice player; dublu-click: ecran complet.
/// Pauza vine după `WAIT`, ca un dublu-click să n-o atingă (`player_tap.rs`).
/// Comenzile de deasupra au `occlude`, ca un click pe un buton să nu ajungă și aici.
fn video_layer(
    state: &mut PlayerState,
    window: &mut Window,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let click = cx.listener(|noctura, event: &ClickEvent, window, cx| {
        if let Some(player) = &mut noctura.player {
            player.wake();
            match tap(event.click_count()) {
                Tap::Play => {
                    let at = player.tap.hold();
                    wait_for_second_click(at, cx);
                }
                Tap::FullScreen => {
                    if player.tap.cancel() {
                        player.toggle_play();
                    }
                    window.toggle_fullscreen();
                }
                Tap::Nothing => {}
            }
        }
        cx.notify();
    });
    // Un rând de rotiță socotim cât o treaptă întreagă de volum (`player_wheel.rs`).
    let wheel = cx.listener(|noctura, event: &ScrollWheelEvent, _, cx| {
        if let Some(player) = &mut noctura.player {
            player.wake();
            player.wheel_volume(f32::from(event.delta.pixel_delta(px(STEP)).y));
        }
        cx.notify();
    });
    div()
        .id("player-video")
        .absolute()
        .size_full()
        .on_click(click)
        .on_scroll_wheel(wheel)
        .child(picture(state, window))
}

/// Tot ce stă peste film, cu aceeași transparență, ca să apară și să dispară împreună.
fn controls(
    state: &PlayerState,
    show: Option<&Show>,
    sleep: &Sleep,
    stats: Option<Div>,
    shield: Shield,
    window: &Window,
    cx: &mut Context<Noctura>,
) -> Div {
    let mut layer = div()
        .absolute()
        .size_full()
        .opacity(state.controls_opacity())
        .child(top_bar(shield, window, cx))
        .child(bottom_bar(state, sleep, window, cx));
    if let Some(stats) = stats {
        layer = layer.child(stats);
    }
    if state.episodes {
        layer = layer.child(episodes_panel(state, show, window, cx));
    }
    if state.subs_menu {
        layer = layer.child(subs_panel(state, window, cx));
    }
    if state.sources_menu {
        layer = layer.child(sources_panel(state, window, cx));
    }
    if state.speed_menu {
        layer = layer.child(speed_panel(state, cx));
    }
    if state.sleep_menu {
        layer = layer.child(sleep_panel(state, sleep, cx));
    }
    if state.picture_menu {
        layer = layer.child(picture_panel(state, cx));
    }
    layer
}

fn on_key(
    noctura: &mut Noctura,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut Context<Noctura>,
) {
    press_keystroke(noctura, &event.keystroke, window, cx);
}

/// O tastă fără Shift sau Ctrl: așa trimite meniul Redare (`player_actions.rs`).
pub fn press(noctura: &mut Noctura, key: &str, window: &mut Window, cx: &mut Context<Noctura>) {
    let keystroke = Keystroke {
        key: key.to_string(),
        ..Default::default()
    };
    press_keystroke(noctura, &keystroke, window, cx);
}

/// Ce face o tastă în player, cu tot cu Shift sau Ctrl (capitole, pași de sincronizare).
fn press_keystroke(
    noctura: &mut Noctura,
    keystroke: &Keystroke,
    window: &mut Window,
    cx: &mut Context<Noctura>,
) {
    let Some(player) = &mut noctura.player else {
        return;
    };
    player.wake();
    // Înaintea literelor simple, ca G și H fără Ctrl să rămână ale subtitrării.
    if let Some(step) = audio_key(keystroke) {
        player.shift_audio(step);
        cx.notify();
        return;
    }
    let shift = keystroke.modifiers.shift;
    // Cmd+G sau Alt+H sunt scurtături ale sistemului, nu pași de subtitrare.
    let modifiers = &keystroke.modifiers;
    let bare = !modifiers.control && !modifiers.platform && !modifiers.alt;
    match keystroke.key.as_str() {
        "space" => player.toggle_play(),
        // Înaintea săgeților simple, care altfel s-ar potrivi și cu Shift.
        "left" if shift => player.previous_chapter(),
        "right" if shift => player.next_chapter(),
        "left" => player.skip(-10.),
        "right" => player.skip(10.),
        "up" => player.change_volume(0.1),
        "down" => player.change_volume(-0.1),
        "m" => {
            player.toggle_mute();
            player.show_volume_hud();
        }
        "s" => player.cycle_subtitles(),
        // Ca în VLC: G aduce subtitrarea mai devreme, H o duce mai târziu.
        "g" if bare => player.shift_subtitles(-delay_step(shift)),
        "h" if bare => player.shift_subtitles(delay_step(shift)),
        // Ca butonul „Sari peste intro”; în rest, Enter nu face nimic în player.
        "enter" if player.skip_intro() => {}
        "f" => window.toggle_fullscreen(),
        "z" => toggle_fill(player),
        // Din ecranul complet, Escape doar iese din el; a doua oară duce înapoi.
        "escape" if window.is_fullscreen() => window.toggle_fullscreen(),
        "escape" => noctura.leave_player(window, cx),
        // Ca pe celelalte ecrane și ca butonul B de pe gamepad: înapoi.
        "backspace" => noctura.leave_player(window, cx),
        _ if more_keys(player, keystroke) => {}
        _ => match episode_step(keystroke) {
            Some(EpisodeStep::Previous) => noctura.start_previous(window, cx),
            Some(EpisodeStep::Next) => noctura.start_next(window, cx),
            None => return,
        },
    }
    cx.notify();
}
