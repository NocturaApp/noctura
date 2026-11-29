//! „Se redă acum” al sistemului: tastele media (⏯ de pe tastatură, căștile) și
//! panoul din Centrul de control, cu titlul și bara de progres. Deocamdată doar pe
//! Mac (`now_playing_mac.rs`); pe Windows și Linux funcțiile de aici nu fac nimic.

/// O comandă venită de la sistem.
#[derive(Debug)]
pub enum Remote {
    Toggle,
    Play,
    Pause,
    /// Sare înainte (pozitiv) sau înapoi (negativ) cu atâtea secunde.
    Skip(f64),
    /// Sare la secunda dată: bara de progres din Centrul de control.
    SeekTo(f64),
    /// Episodul următor (tasta ⏭).
    Next,
}

/// Ce arată sistemul despre filmul care rulează. Pe Windows și Linux nu-l citește nimeni.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub struct Info {
    /// Același titlu ca în player; la un serial, cu episodul („S1 E4”).
    pub title: String,
    pub duration: f64,
    pub position: f64,
    pub playing: bool,
}

#[cfg(target_os = "macos")]
pub use crate::now_playing_mac::start;
#[cfg(target_os = "macos")]
pub use crate::now_playing_mac_info::{clear, show};

/// Fără sistem care să trimită comenzi, canalul se închide imediat.
#[cfg(not(target_os = "macos"))]
pub fn start() -> futures::channel::mpsc::UnboundedReceiver<Remote> {
    futures::channel::mpsc::unbounded().1
}

#[cfg(not(target_os = "macos"))]
pub fn show(_info: &Info) {}

#[cfg(not(target_os = "macos"))]
pub fn clear() {}
