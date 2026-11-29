//! Ține minte fereastra principală între porniri: dacă era mărită și cât de mare era
//! când nu era mărită. Altfel, pe Windows, cine o mărise o regăsea la fiecare pornire
//! iar la 1440×900. Stă în `window.json`, lângă `prefs.json`; poziția nu o ținem
//! minte, ca o fereastră să nu se deschidă pe un monitor care între timp a fost scos.

use gpui::{App, Pixels, Size, Window, WindowBounds, px, size};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedWindow {
    pub maximized: bool,
    pub width: f32,
    pub height: f32,
}

impl Default for SavedWindow {
    fn default() -> Self {
        SavedWindow {
            maximized: false,
            width: 1440.,
            height: 900.,
        }
    }
}

impl SavedWindow {
    pub fn size(&self) -> Size<Pixels> {
        size(px(self.width), px(self.height))
    }
}

/// Ce scriem pe disc din starea ferestrei de acum. `before` e ce era salvat, pentru
/// cazurile în care sistemul nu ne spune mărimea normală.
fn from_bounds(bounds: WindowBounds, before: SavedWindow) -> SavedWindow {
    let (maximized, bounds) = match bounds {
        // Pe Linux GPUI dă pentru o fereastră mărită mărimea ecranului, nu pe cea normală.
        WindowBounds::Maximized(_) if cfg!(target_os = "linux") => {
            return SavedWindow {
                maximized: true,
                ..before
            };
        }
        WindowBounds::Maximized(bounds) => (true, bounds),
        // Ecranul întreg (de obicei pentru un film) nu e o alegere pentru pornire:
        // aplicația se redeschide în fereastră, la mărimea dinainte de ecranul întreg.
        WindowBounds::Fullscreen(bounds) => (false, bounds),
        WindowBounds::Windowed(bounds) => (false, bounds),
    };
    let width = f32::from(bounds.size.width);
    let height = f32::from(bounds.size.height);
    // O mărime absurdă (0×0 dacă sistemul n-a știut-o) nu trebuie să ajungă la pornire.
    if width < 640. || height < 360. {
        return SavedWindow {
            maximized,
            ..before
        };
    }
    SavedWindow {
        maximized,
        width,
        height,
    }
}

/// Salvează fereastra la închiderea ei (X pe Windows și Linux, butonul roșu pe macOS)
/// și la ieșirea din aplicație (Cmd+Q), unde fereastra nu mai e întrebată dacă se închide.
pub fn save_on_close(window: &mut Window, cx: &mut App) {
    window.on_window_should_close(cx, |window, _| {
        save_from(window);
        true
    });
    let handle = window.window_handle();
    cx.on_app_quit(move |cx| {
        // După X fereastra nu mai există; a fost salvată deja mai sus.
        let _ = handle.update(cx, |_, window, _| save_from(window));
        async {}
    })
    .detach();
}

fn save_from(window: &Window) {
    let saved = from_bounds(window.window_bounds(), crate::window_file::load());
    crate::window_file::save(&saved);
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Bounds, point};

    fn bounds(width: f32, height: f32) -> Bounds<Pixels> {
        Bounds {
            origin: point(px(0.), px(0.)),
            size: size(px(width), px(height)),
        }
    }

    #[test]
    fn windowed_keeps_its_size() {
        let saved = from_bounds(
            WindowBounds::Windowed(bounds(1000., 700.)),
            SavedWindow::default(),
        );
        assert_eq!(
            saved,
            SavedWindow {
                maximized: false,
                width: 1000.,
                height: 700.
            }
        );
    }

    #[test]
    fn fullscreen_reopens_windowed() {
        let saved = from_bounds(
            WindowBounds::Fullscreen(bounds(1200., 800.)),
            SavedWindow::default(),
        );
        assert!(!saved.maximized);
        assert_eq!(saved.width, 1200.);
    }

    #[test]
    fn a_zero_size_keeps_the_old_one() {
        let saved = from_bounds(
            WindowBounds::Windowed(bounds(0., 0.)),
            SavedWindow::default(),
        );
        assert_eq!(saved, SavedWindow::default());
    }
}
