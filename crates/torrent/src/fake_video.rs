//! Un fișier cu nume de film, dar cu altceva în el: un program, o arhivă sau o
//! listă de redare care ar trimite playerul spre alte adrese, pe lângă VPN. Numele
//! nu ajunge, așa că ne uităm la primii octeți, înainte ca playerul să primească ceva.
//! Refuzăm doar ce recunoaștem sigur: un film cu un început ciudat trece mai departe.

use std::sync::{Arc, Mutex};

use crate::engine::Engine;

/// Infohash-urile dovedite false cât merge motorul; aplicația le ia de aici.
pub type Fakes = Arc<Mutex<Vec<String>>>;

/// Câți octeți de la început ajung ca să recunoaștem fișierul.
pub const HEAD: usize = 16;

/// Începuturile programelor (Windows, Linux, Mac) și ale arhivelor.
const NOT_FILMS: [&[u8]; 9] = [
    b"MZ",
    b"\x7fELF",
    b"\xcf\xfa\xed\xfe",
    b"\xca\xfe\xba\xbe",
    b"PK\x03\x04",
    b"Rar!",
    b"7z\xbc\xaf\x27\x1c",
    b"%PDF",
    b"MSCF",
];

pub fn is_not_film(head: &[u8]) -> bool {
    for start in NOT_FILMS {
        if head.starts_with(start) {
            return true;
        }
    }
    is_text(head)
}

/// Scripturile, paginile web și listele de redare sunt text; niciun format video
/// nu începe cu atâtea litere la rând.
fn is_text(head: &[u8]) -> bool {
    if head.len() < HEAD {
        return false;
    }
    // Unele programe pun în fața textului trei octeți care spun „UTF-8”.
    let text = head.strip_prefix(b"\xef\xbb\xbf").unwrap_or(head);
    for byte in text {
        if !byte.is_ascii_graphic() && !byte.is_ascii_whitespace() {
            return false;
        }
    }
    true
}

pub fn mark(fakes: &Fakes, info_hash: &str) {
    let mut known = fakes
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let hash = info_hash.to_lowercase();
    if !known.contains(&hash) {
        known.push(hash);
    }
}

impl Engine {
    /// Torentele dovedite false de când merge motorul.
    pub fn fakes(&self) -> Vec<String> {
        let known = &self.shared.fakes;
        let known = known
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        known.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn programs_archives_and_playlists_are_not_films() {
        assert!(is_not_film(b"MZ\x90\0\x03\0\0\0\x04\0\0\0\xff\xff\0\0"));
        assert!(is_not_film(b"PK\x03\x04\x14\0\0\0\x08\0\0\0\0\0\0\0"));
        assert!(is_not_film(b"[playlist]\nFile1="));
        assert!(is_not_film(b"#EXTM3U\r\nhttp://x"));
        assert!(is_not_film(b"\xef\xbb\xbf<html><head>\n"));
    }

    #[test]
    fn real_films_pass() {
        // MKV, MP4, AVI, OGV, MPEG-TS, MPEG și WMV.
        assert!(!is_not_film(
            b"\x1a\x45\xdf\xa3\xa3\x42\x86\x81\x01\x42\xf7\x81\x01\x42\xf2\x81"
        ));
        assert!(!is_not_film(b"\0\0\0\x20ftypisom\0\0\x02\0"));
        assert!(!is_not_film(b"RIFF\x24\x10\0\0AVI LIST"));
        assert!(!is_not_film(b"OggS\0\x02\0\0\0\0\0\0\0\0\0\0"));
        assert!(!is_not_film(b"G@\0\x10\0\0\xb0\r\0\x01\xc1\0\0\0\x01\xf0"));
        assert!(!is_not_film(
            b"\0\0\x01\xba\x44\0\x04\0\x04\x01\0\0\0\0\0\0"
        ));
        assert!(!is_not_film(
            b"\x30\x26\xb2\x75\x8e\x66\xcf\x11\xa6\xd9\0\xaa\0\x62\xce\x6c"
        ));
        // Un fișier prea scurt nu dovedește nimic.
        assert!(!is_not_film(b"film"));
    }
}
