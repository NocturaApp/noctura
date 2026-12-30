//! Torente false: un „film” care vine la pachet cu un program (`.exe` și altele),
//! adesea un virus. Add-on-ul dă doar numele torrentului, care arată ca al unui film
//! obișnuit; programul se vede abia în lista de fișiere. O verificăm înainte de
//! descărcare, deci din torrentul fals nu ajunge nimic pe disc. În cursă
//! (`race.rs`), un fals iese și câștigă alt candidat.

use std::fmt;

use crate::files::TorrentFile;

/// Terminații de programe și scripturi. Arhivele nu sunt aici: torentele de la
/// Internet Archive au uneori un `.zip` cu poze, lângă un film adevărat.
const PROGRAMS: [&str; 7] = [".exe", ".msi", ".bat", ".cmd", ".scr", ".lnk", ".vbs"];

/// Un tip separat, ca `NoSpace`, ca aplicația să poată spune omului de ce s-a oprit.
#[derive(Debug)]
pub struct FakeTorrent {
    /// Programul găsit, pentru jurnal.
    pub program: String,
}

impl fmt::Display for FakeTorrent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "torrent fals, are un program în el: {}", self.program)
    }
}

impl std::error::Error for FakeTorrent {}

impl FakeTorrent {
    /// Eroarea venită de la `Engine::open` spune că torrentul e fals?
    pub fn is(error: &anyhow::Error) -> bool {
        error.downcast_ref::<FakeTorrent>().is_some()
    }
}

/// Refuză torrentul care are vreun program, oriunde în folderele lui.
pub fn check_files(files: &[TorrentFile]) -> Result<(), FakeTorrent> {
    for file in files {
        let name = file.name.to_lowercase();
        for ending in PROGRAMS {
            if name.trim_end().ends_with(ending) {
                return Err(FakeTorrent {
                    program: file.name.clone(),
                });
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(names: &[&str]) -> Vec<TorrentFile> {
        let mut files = Vec::new();
        for (index, name) in names.iter().enumerate() {
            files.push(TorrentFile {
                index,
                name: name.to_string(),
                len: 1,
            });
        }
        files
    }

    #[test]
    fn a_film_with_a_program_is_fake() {
        // Așa arăta torrentul fals văzut pe 30 decembrie 2026.
        assert!(check_files(&files(&["Film.1080p.WEB.exe", "readme/readme.mkv"])).is_err());
        assert!(check_files(&files(&["film.mkv", "Codec/SETUP.EXE"])).is_err());
    }

    #[test]
    fn a_usual_film_is_not_fake() {
        let usual = [
            "Film.mkv",
            "Subs/en.srt",
            "poster.jpg",
            "poze.zip",
            "the.exe.story.mp4",
        ];
        assert!(check_files(&files(&usual)).is_ok());
    }

    #[test]
    fn the_app_recognizes_the_error() {
        let error = anyhow::Error::from(check_files(&files(&["a.exe"])).unwrap_err());
        assert!(FakeTorrent::is(&error));
        assert!(!FakeTorrent::is(&anyhow::anyhow!("altceva")));
    }
}
