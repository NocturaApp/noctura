//! Locul din stânga barelor de sus. Pe macOS butoanele ferestrei (roșu, galben,
//! verde) stau peste aplicație, deci barele lasă loc pentru ele. Pe Windows și pe
//! Linux butoanele sunt în bara de titlu a sistemului, deasupra aplicației, iar
//! locul acela rămânea gol: logo-ul stătea mult mai la dreapta decât textul.

use gpui::Window;

/// `room` pe macOS cât timp se văd butoanele; altfel `edge`, marginea obișnuită.
pub fn left_room(window: &Window, room: f32, edge: f32) -> f32 {
    match cfg!(target_os = "macos") && !window.is_fullscreen() {
        true => room,
        false => edge,
    }
}
