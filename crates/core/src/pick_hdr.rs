//! HDR și Dolby Vision, citite din textul variantei. mpv desenează pentru
//! fereastra noastră cu randarea lui veche (`vo=libmpv`), care face HDR10 frumos
//! pe un ecran obișnuit, dar nu știe Dolby Vision fără strat HDR (profilul 5):
//! filmul iese verde și mov. Sursele „DV” fără „HDR” sunt de obicei exact așa,
//! deci „Redă” le ocolește (`pick_score.rs`).

use crate::pick_text::words;

/// Sursa spune HDR (HDR10, HDR10+): imaginea merge pe orice ecran.
pub fn is_hdr(labels: &[String]) -> bool {
    for label in labels {
        for word in words(label) {
            if matches!(word.as_str(), "hdr" | "hdr10" | "hdr10plus" | "hlg") {
                return true;
            }
        }
    }
    false
}

/// Sursa spune Dolby Vision, dar nu și HDR: probabil profilul 5, cu culori greșite.
pub fn dolby_vision_only(labels: &[String]) -> bool {
    let mut vision = false;
    for label in labels {
        let found = words(label);
        let has = |word: &str| found.iter().any(|w| w == word);
        vision = vision || has("dv") || has("dovi") || (has("dolby") && has("vision"));
    }
    vision && !is_hdr(labels)
}
