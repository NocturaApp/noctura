//! Panoul „Se redă acum” pe Mac, prin `MPNowPlayingInfoCenter`: titlul, durata,
//! poziția și dacă rulează. Cu poziția și viteza, macOS mișcă singur bara de
//! progres, deci ajunge să-i spunem din când în când unde suntem.

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_foundation::{NSDictionary, NSNumber, NSString};
use objc2_media_player::{
    MPMediaItemPropertyPlaybackDuration, MPMediaItemPropertyTitle, MPNowPlayingInfoCenter,
    MPNowPlayingInfoPropertyElapsedPlaybackTime, MPNowPlayingInfoPropertyPlaybackRate,
    MPNowPlayingPlaybackState,
};

use crate::now_playing::Info;

pub fn show(info: &Info) {
    let rate = match info.playing {
        true => 1.,
        false => 0.,
    };
    let state = match info.playing {
        true => MPNowPlayingPlaybackState::Playing,
        false => MPNowPlayingPlaybackState::Paused,
    };
    // SAFETY: cheile sunt constantele MediaPlayer, iar valorile au tipurile cerute de ele.
    unsafe {
        let keys = [
            MPMediaItemPropertyTitle,
            MPMediaItemPropertyPlaybackDuration,
            MPNowPlayingInfoPropertyElapsedPlaybackTime,
            MPNowPlayingInfoPropertyPlaybackRate,
        ];
        let values = [
            text(&info.title),
            number(info.duration),
            number(info.position),
            number(rate),
        ];
        let dictionary = NSDictionary::from_retained_objects(&keys, &values);
        let center = MPNowPlayingInfoCenter::defaultCenter();
        center.setNowPlayingInfo(Some(&dictionary));
        center.setPlaybackState(state);
    }
}

/// La ieșirea din player: tastele media nu mai sunt ale noastre.
pub fn clear() {
    // SAFETY: fără informații, centrul doar golește panoul.
    unsafe {
        let center = MPNowPlayingInfoCenter::defaultCenter();
        center.setNowPlayingInfo(None);
        center.setPlaybackState(MPNowPlayingPlaybackState::Stopped);
    }
}

fn text(value: &str) -> Retained<AnyObject> {
    // SAFETY: orice obiect Objective-C e și un `AnyObject`.
    unsafe { Retained::cast_unchecked(NSString::from_str(value)) }
}

fn number(value: f64) -> Retained<AnyObject> {
    // SAFETY: orice obiect Objective-C e și un `AnyObject`.
    unsafe { Retained::cast_unchecked(NSNumber::new_f64(value)) }
}
