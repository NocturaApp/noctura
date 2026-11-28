//! Starea playerului: ce titlu rulează, dacă e pe pauză, dacă se văd comenzile
//! și panoul cu detaliile stream-ului. Redarea propriu-zisă o face `Video`; aici
//! sunt doar deciziile pe care le iau butoanele și tastele.

use std::time::Instant;

use gpui::{App, FocusHandle};

use swell_torrent::Opened;

use crate::catalog::Item;
use crate::next_up::NextUp;
use crate::player_video::Video;
use crate::subs_state::Subs;
use crate::swell::Screen;

pub struct PlayerState {
    pub item: Item,
    /// `None` dacă filmul nu s-a putut deschide; atunci rămâne imaginea titlului.
    pub video: Option<Video>,
    /// Torrentul din care vine filmul, după ce e pregătit; `None` la un link direct.
    pub torrent: Option<Opened>,
    /// Fișierul în istoricul de vizionare, ca poziția să se poată salva; `None`
    /// până e gata torrentul și pentru linkurile directe.
    pub file_id: Option<i64>,
    pub playing: bool,
    /// Mesajul din mijlocul ecranului când filmul n-a putut porni (de exemplu, disc plin).
    pub notice: Option<&'static str>,
    /// Sunetul: `volume` rămâne neschimbat pe mut, ca să revină la același nivel.
    pub muted: bool,
    pub volume: f32,
    /// Glisorul de volum se vede cât timp mouse-ul e peste butonul de volum.
    pub volume_open: bool,
    /// Crește la fiecare deschidere a glisorului, ca animația lui să pornească din nou.
    pub volume_opened: usize,
    /// Ultima atingere a butonului sau a glisorului de volum; vezi `player_sound.rs`.
    pub volume_tapped_at: Option<Instant>,
    /// Când s-a schimbat sunetul de la tastatură, pentru mesajul din mijlocul ecranului.
    pub volume_hud_at: Option<Instant>,
    pub stats: bool,
    /// Ecranul la care duce „Înapoi”.
    pub back_to: Screen,
    /// Playerul ia focusul, ca Space, săgețile și Escape să ajungă la el.
    pub focus: FocusHandle,
    /// Ultima mișcare a mouse-ului sau ultima tastă; vezi `player_idle.rs`.
    pub active_at: Instant,
    /// Când au reapărut comenzile, pentru estomparea la intrare.
    pub shown_at: Instant,
    /// Subtitrările de la add-on-uri; vezi `player_subs.rs`.
    pub subs: Subs,
    /// Episodul următor dintr-un serial; vezi `next_up.rs`.
    pub next: NextUp,
}

impl PlayerState {
    /// Pornește playerul, gata să redea de cum sosește filmul (vezi `swell_movie.rs`),
    /// ca după un click pe „Redă”.
    pub fn open(item: Item, back_to: Screen, cx: &mut App) -> Self {
        let mut video = Video::open();
        if let Some(video) = &mut video {
            video.play();
        }
        let now = Instant::now();
        PlayerState {
            item,
            video,
            torrent: None,
            file_id: None,
            playing: true,
            notice: None,
            muted: false,
            volume: 1.,
            volume_open: false,
            volume_opened: 0,
            volume_tapped_at: None,
            volume_hud_at: None,
            stats: false,
            back_to,
            focus: cx.focus_handle(),
            active_at: now,
            shown_at: now,
            subs: Subs::default(),
            next: NextUp::default(),
        }
    }

    pub fn toggle_play(&mut self) {
        // De la final, „Redă” o ia de la capăt.
        if !self.playing && self.at_end() {
            self.seek(0.);
        }
        self.playing = !self.playing;
        if let Some(video) = &mut self.video {
            match self.playing {
                true => video.play(),
                false => video.pause(),
            }
        }
    }

    /// Sare înainte (pozitiv) sau înapoi (negativ) cu `seconds` secunde.
    pub fn skip(&mut self, seconds: f64) {
        let target = self.position() + seconds;
        self.seek(target);
    }

    /// Sare la o fracțiune din film, între 0 și 1: un click pe bara de progres.
    pub fn seek_fraction(&mut self, fraction: f32) {
        let target = self.duration() * fraction.clamp(0., 1.) as f64;
        self.seek(target);
    }

    fn seek(&mut self, seconds: f64) {
        let end = self.duration();
        if let Some(video) = &mut self.video {
            video.seek(seconds.clamp(0., end));
        }
    }

    /// La finalul filmului playerul se oprește singur; trecem și noi pe pauză,
    /// ca butonul să arate „Redă” și comenzile să rămână pe ecran.
    pub fn stop_at_end(&mut self) {
        if self.playing && self.at_end() {
            self.playing = false;
        }
    }

    pub fn at_end(&self) -> bool {
        let end = self.duration();
        end > 0. && self.position() >= end - 0.1
    }

    pub fn position(&self) -> f64 {
        match &self.video {
            Some(video) => video.position(),
            None => 0.,
        }
    }

    pub fn duration(&self) -> f64 {
        match &self.video {
            Some(video) => video.duration(),
            None => 0.,
        }
    }
}
