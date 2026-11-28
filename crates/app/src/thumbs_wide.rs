//! Copia lată (16:9) a unei miniaturi, pentru cardurile de pe Acasă. GPUI rotunjește
//! colțurile pozei după mărimea ei de după `Cover`, nu după card: un poster vertical
//! (300×450) iese mult din card, colțurile lui rotunjite cad în afara cardului, iar
//! pe ecran rămân colțuri drepte. Tăiată dinainte la 16:9, poza are exact mărimea
//! cardului și colțurile se văd rotunjite. Tăiem din mijloc, ca `Cover`, deci cardul
//! arată aceeași parte a pozei ca până acum.

use std::path::{Path, PathBuf};

use anyhow::Result;
use gpui::{Img, img};
use image::{ImageFormat, ImageReader};

use crate::catalog::Art;
use crate::thumbs::{art_image, download_of, folder, is_ready, mark_ready, safe_name};

const WIDE: f32 = 16. / 9.;

/// Sub diferența asta poza e deja cât cardul (300×169 e 1,775, nu fix 16:9).
const CLOSE_ENOUGH: f32 = 0.02;

/// Poza de pe card: copia lată, dacă poza titlului avea altă formă, altfel poza întreagă.
pub fn card_image(art: &Art) -> Option<Img> {
    if let Some((key, _)) = download_of(art)
        && is_ready(&wide_key(&key))
    {
        return Some(img(wide_file(&key)));
    }
    art_image(art)
}

/// Face copia lată lângă miniatura `key`, dacă e nevoie de ea. Rulează pe firul
/// tokio, odată pe pornire pentru fiecare poză: antetul se citește fără decodare,
/// iar o poză deja lată nu se mai decodează deloc.
pub fn make_wide(key: &str, path: &Path) {
    let wide = wide_file(key);
    if !wide.exists() {
        match crop(path, &wide) {
            Ok(true) => {}
            Ok(false) => return,
            Err(error) => {
                eprintln!("noctura: nu pot tăia miniatura {key} la 16:9: {error:#}");
                return;
            }
        }
    }
    mark_ready(&wide_key(key));
}

/// „.card”, nu „.wide” ca înainte: copiile vechi erau postere tăiate, iar sub alt
/// nume se fac din nou, din fundal când titlul are unul. Cele vechi pleacă la curățenie.
pub fn wide_file(key: &str) -> PathBuf {
    folder().join(format!("{}.card.jpg", safe_name(key)))
}

pub fn wide_key(key: &str) -> String {
    format!("{key}.wide")
}

/// `false` când poza e deja aproape 16:9 și cardul o poate folosi întreagă.
fn crop(from: &Path, to: &Path) -> Result<bool> {
    let size = imagesize::size(from)?;
    let Some((x, y, width, height)) = wide_rect(size.width as u32, size.height as u32) else {
        return Ok(false);
    };
    // Unele miniaturi de pe archive.org sunt PNG, deși le salvăm ca „.jpg”.
    let picture = ImageReader::open(from)?.with_guessed_format()?.decode()?;
    // Nu „.part”: `prune` șterge fișierele `.part` și ar putea lua unul pe jumătate scris.
    let part = to.with_extension("cut");
    picture
        .crop_imm(x, y, width, height)
        .to_rgb8()
        .save_with_format(&part, ImageFormat::Jpeg)?;
    // Aceeași poză poate veni din două rânduri deodată; dacă cealaltă cerere a
    // terminat prima, copia e deja la locul ei.
    match std::fs::rename(&part, to) {
        Ok(()) => Ok(true),
        Err(_) if to.exists() => Ok(true),
        Err(error) => Err(error.into()),
    }
}

/// Dreptunghiul 16:9 din mijlocul pozei (x, y, lățime, înălțime); `None` când poza
/// e deja aproape 16:9.
pub fn wide_rect(width: u32, height: u32) -> Option<(u32, u32, u32, u32)> {
    if width == 0 || height == 0 {
        return None;
    }
    let ratio = width as f32 / height as f32;
    if (ratio - WIDE).abs() < CLOSE_ENOUGH {
        return None;
    }
    match ratio > WIDE {
        true => {
            let cut = (height as f32 * WIDE).round() as u32;
            Some(((width - cut) / 2, 0, cut, height))
        }
        false => {
            let cut = (width as f32 / WIDE).round() as u32;
            Some((0, (height - cut) / 2, width, cut))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::wide_rect;

    #[test]
    fn a_poster_keeps_its_middle_band() {
        assert_eq!(wide_rect(300, 450), Some((0, 140, 300, 169)));
    }

    #[test]
    fn a_wide_picture_stays_whole() {
        assert_eq!(wide_rect(1920, 1080), None);
        assert_eq!(wide_rect(300, 169), None);
    }

    #[test]
    fn a_panorama_keeps_its_middle() {
        assert_eq!(wide_rect(400, 100), Some((111, 0, 178, 100)));
    }
}
