//! Tastele media pe Mac, prin `MPRemoteCommandCenter`. macOS trimite ⏯, ⏭ și
//! comenzile din Centrul de control aplicației care a spus ultima ce redă
//! (`now_playing_mac_info.rs`). Fiecare comandă doar pune un `Remote` în canal;
//! aplicația îl ia pe firul ei (`noctura_now_playing.rs`).

use std::ptr::NonNull;

use block2::RcBlock;
use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use objc2_foundation::{NSArray, NSNumber};
use objc2_media_player::{
    MPChangePlaybackPositionCommandEvent, MPRemoteCommand, MPRemoteCommandCenter,
    MPRemoteCommandEvent, MPRemoteCommandHandlerStatus, MPSkipIntervalCommandEvent,
};

use crate::now_playing::Remote;

/// Cât sar butoanele ⏪/⏩ din Centrul de control, ca săgețile din player.
const SKIP: f64 = 10.;

/// Se cheamă o singură dată, la pornire.
pub fn start() -> UnboundedReceiver<Remote> {
    let (sender, receiver) = unbounded();
    // SAFETY: comenzile se configurează pe firul principal, de unde pornește aplicația.
    unsafe {
        let center = MPRemoteCommandCenter::sharedCommandCenter();
        on(&center.togglePlayPauseCommand(), &sender, |_| {
            Remote::Toggle
        });
        on(&center.playCommand(), &sender, |_| Remote::Play);
        on(&center.pauseCommand(), &sender, |_| Remote::Pause);
        on(&center.nextTrackCommand(), &sender, |_| Remote::Next);
        on(&center.changePlaybackPositionCommand(), &sender, seek_to);
        let intervals = NSArray::from_retained_slice(&[NSNumber::new_f64(SKIP)]);
        let forward = center.skipForwardCommand();
        forward.setPreferredIntervals(&intervals);
        on(&forward, &sender, |event| Remote::Skip(interval(event)));
        let backward = center.skipBackwardCommand();
        backward.setPreferredIntervals(&intervals);
        on(&backward, &sender, |event| Remote::Skip(-interval(event)));
    }
    receiver
}

/// Pornește comanda și o leagă de canal; `make` traduce evenimentul într-un `Remote`.
unsafe fn on(
    command: &MPRemoteCommand,
    sender: &UnboundedSender<Remote>,
    make: fn(NonNull<MPRemoteCommandEvent>) -> Remote,
) {
    let sender = sender.clone();
    let handler = RcBlock::new(move |event: NonNull<MPRemoteCommandEvent>| {
        match sender.unbounded_send(make(event)) {
            Ok(()) => MPRemoteCommandHandlerStatus::Success,
            Err(_) => MPRemoteCommandHandlerStatus::CommandFailed,
        }
    });
    unsafe {
        command.setEnabled(true);
        // Centrul de comenzi ține el blocul; ținta întoarsă ne-ar trebui doar la scoatere.
        let _ = command.addTargetWithHandler(&handler);
    }
}

fn interval(event: NonNull<MPRemoteCommandEvent>) -> f64 {
    // SAFETY: vine doar de la comenzile de sărit, care trimit acest tip de eveniment.
    unsafe {
        event
            .cast::<MPSkipIntervalCommandEvent>()
            .as_ref()
            .interval()
    }
}

fn seek_to(event: NonNull<MPRemoteCommandEvent>) -> Remote {
    // SAFETY: vine doar de la `changePlaybackPositionCommand`.
    let event = unsafe {
        event
            .cast::<MPChangePlaybackPositionCommandEvent>()
            .as_ref()
    };
    Remote::SeekTo(unsafe { event.positionTime() })
}
