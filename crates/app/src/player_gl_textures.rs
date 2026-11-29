//! Fabrica de texturi a ferestrei (Linux și Windows), în care desenează mpv cadrele
//! filmului pe placa video (`player_mpv_render_gl.rs`). O dă doar fereastra, iar
//! firul `noctura-video` n-are fereastră, deci o ținem aici de la primul desen.

use std::sync::OnceLock;

use gpui::{VideoTextures, Window};

static TEXTURES: OnceLock<Option<VideoTextures>> = OnceLock::new();

/// Din desenul ferestrei principale; doar prima dată face ceva.
pub fn remember(window: &Window) {
    if TEXTURES.get().is_none() {
        let _ = TEXTURES.set(window.video_textures());
    }
}

/// `None` înainte de primul desen sau dacă placa video nu poate împărți texturi.
pub fn textures() -> Option<VideoTextures> {
    TEXTURES.get()?.clone()
}
