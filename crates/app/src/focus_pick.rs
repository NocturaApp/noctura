//! Alegerea țintei următoare, ca pe un televizor: cea mai apropiată în direcția
//! apăsată. Doar geometrie, fără GPUI în jur, ca regulile să se vadă ușor.

use gpui::{Pixels, Point};

use crate::focus_nav::Target;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

/// Stânga/dreapta: abaterea în sus sau în jos costă dublu, ca focusul să rămână
/// pe același rând de carduri și să nu sară într-un rând vecin.
const LINE_WEIGHT: f32 = 2.;
/// Sus/jos: distanța pe verticală costă triplu, ca focusul să treacă în rândul cel
/// mai apropiat, chiar dacă butonul din el e mai într-o parte. Altfel, de pe un
/// card din dreapta, „sus” sărea peste butoanele de sub titlu, direct în meniu.
const ROW_WEIGHT: f32 = 3.;

/// Cea mai apropiată țintă de la `from` spre `dir`. Contează doar țintele al
/// căror centru e cu adevărat în partea aceea, nu și cele de pe același rând.
pub fn toward(targets: &[Target], from: Point<Pixels>, dir: Dir) -> Option<Target> {
    let mut best = None;
    let mut best_score = f32::MAX;
    for target in targets {
        let centre = target.bounds.center();
        let dx = f32::from(centre.x - from.x);
        let dy = f32::from(centre.y - from.y);
        let (ahead, score) = match dir {
            Dir::Up => (-dy, ROW_WEIGHT * -dy + dx.abs()),
            Dir::Down => (dy, ROW_WEIGHT * dy + dx.abs()),
            Dir::Left => (-dx, -dx + LINE_WEIGHT * dy.abs()),
            Dir::Right => (dx, dx + LINE_WEIGHT * dy.abs()),
        };
        if ahead < 1. {
            continue;
        }
        if score < best_score {
            best_score = score;
            best = Some(target.clone());
        }
    }
    best
}

/// Ținta cu centrul cel mai aproape de `point`. Așa focusul rămâne pe același
/// buton de la o desenare la alta, chiar dacă butonul s-a mutat puțin.
pub fn closest(targets: &[Target], point: Point<Pixels>) -> Option<Target> {
    let mut best = None;
    let mut best_distance = f32::MAX;
    for target in targets {
        let centre = target.bounds.center();
        let dx = f32::from(centre.x - point.x);
        let dy = f32::from(centre.y - point.y);
        let distance = dx * dx + dy * dy;
        if distance < best_distance {
            best_distance = distance;
            best = Some(target.clone());
        }
    }
    best
}

/// Prima țintă când nimic nu are încă focusul: cea vizibilă cea mai apropiată
/// de colțul din stânga-sus, de unde începe și cititul.
pub fn first(targets: &[Target]) -> Option<Target> {
    let mut visible = Vec::new();
    for target in targets {
        if target.clip.size.width > Pixels::ZERO && target.clip.size.height > Pixels::ZERO {
            visible.push(target.clone());
        }
    }
    closest(&visible, Point::default())
}

/// Ținta de sub mouse, dacă e una. Ultima notată stă deasupra celorlalte.
pub fn under(targets: &[Target], point: Point<Pixels>) -> Option<Target> {
    let mut found = None;
    for target in targets {
        if target.bounds.contains(&point) {
            found = Some(target.clone());
        }
    }
    found
}
