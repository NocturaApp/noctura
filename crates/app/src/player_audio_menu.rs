//! Secțiunea „Sunet” din panoul de subtitrări (`player_subs_menu.rs`): pistele
//! audio ale filmului, cu cea care se aude în coral. Apare doar când sunt cel
//! puțin două piste, ca la un film obișnuit panoul să rămână cum era.

use gpui::{ClickEvent, Context, Div, ParentElement, Stateful};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::player::PlayerState;
use crate::player_mpv_audio::audio_label;
use crate::player_subs_menu::{heading, line};
use crate::theme::{ACCENT, TEXT};

/// Lista se citește din mpv la fiecare desenare a panoului, deci e mereu cea de
/// acum, și după ce s-a încărcat filmul. Sunt câteva proprietăți, nu costă nimic.
pub fn audio_section(
    mut panel: Stateful<Div>,
    state: &PlayerState,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let Some(video) = &state.video else {
        return panel;
    };
    let tracks = video.audio_tracks();
    if tracks.len() < 2 {
        return panel;
    }
    panel = panel.child(heading(tr("Sunet")));
    for (position, track) in tracks.iter().enumerate() {
        let color = match track.selected {
            true => ACCENT,
            false => TEXT,
        };
        let id = track.id;
        let pick = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
            if let Some(player) = &mut noctura.player {
                if let Some(video) = &player.video {
                    video.choose_audio(id);
                }
                player.wake();
            }
            cx.notify();
        });
        let label = audio_label(track, position);
        panel = panel.child(line(("player-audio-choice", position), label, color).on_press(pick));
    }
    panel
}
