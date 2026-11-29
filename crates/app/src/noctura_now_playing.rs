//! Tastele media și „Se redă acum” (`now_playing.rs`) legate de player: comenzile
//! de la sistem fac ce fac butoanele din player, iar sistemul află o dată pe
//! secundă (din bucla `watch_next`) ce rulează și unde a ajuns.

use futures::StreamExt;
use gpui::{Context, Window};

use crate::episode_ref::shown_name;
use crate::noctura::{Noctura, Screen};
use crate::now_playing::{self, Info, Remote};
use crate::tmdb_titles::card_title;

impl Noctura {
    /// Din `new`: comenzile vin pe firul sistemului, le aplicăm aici.
    pub fn listen_to_media_keys(window: &Window, cx: &mut Context<Self>) {
        let mut remotes = now_playing::start();
        cx.spawn_in(window, async move |noctura, cx| {
            while let Some(remote) = remotes.next().await {
                let done = noctura.update_in(cx, |noctura, window, cx| {
                    noctura.on_remote(remote, window, cx)
                });
                if done.is_err() {
                    return;
                }
            }
        })
        .detach();
    }

    fn on_remote(&mut self, remote: Remote, window: &mut Window, cx: &mut Context<Self>) {
        eprintln!("noctura: comandă media de la sistem: {remote:?}");
        if self.screen != Screen::Player {
            return;
        }
        if let Remote::Next = remote {
            return self.start_next(window, cx);
        }
        let Some(player) = &mut self.player else {
            return;
        };
        player.wake();
        match remote {
            Remote::Toggle => player.toggle_play(),
            Remote::Play if !player.playing => player.toggle_play(),
            Remote::Pause if player.playing => player.toggle_play(),
            Remote::Skip(seconds) => player.skip(seconds),
            Remote::SeekTo(seconds) => player.skip(seconds - player.position()),
            _ => {}
        }
        self.show_now_playing();
        cx.notify();
    }

    /// Ce rulează, pentru panoul sistemului; cheamă `watch_next` o dată pe secundă.
    pub fn show_now_playing(&self) {
        let Some(player) = &self.player else {
            return;
        };
        let name = card_title(&player.item.id, &player.item.name);
        now_playing::show(&Info {
            title: shown_name(&name, player.item.episode.as_ref()),
            duration: player.duration(),
            position: player.position(),
            playing: player.playing,
        });
    }
}
