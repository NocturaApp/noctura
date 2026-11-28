//! Alege fișierul de redat dintr-un torrent: cel mai mare fișier video. Un torrent
//! de la Internet Archive are și poze, subtitrări, documentare sau variante mai mici
//! ale filmului; descărcăm doar filmul, ca restul să nu ocupe rețeaua și discul.

use std::path::Path;

use librqbit::{ByteBufOwned, ValidatedTorrentMetaV1Info};

/// Extensiile pe care mpv le redă și care apar în torrentele obișnuite.
const VIDEO: [&str; 11] = [
    "mp4", "m4v", "mkv", "webm", "avi", "mov", "ogv", "mpg", "mpeg", "ts", "wmv",
];

/// Un fișier din torrent. Indexul e poziția lui în torrent, cum îl numără librqbit.
pub struct TorrentFile {
    pub index: usize,
    pub name: String,
    pub len: u64,
}

/// Lista fișierelor din torrent, cu numele complet (cu tot cu subfoldere).
pub fn list(info: &ValidatedTorrentMetaV1Info<ByteBufOwned>) -> Vec<TorrentFile> {
    let mut files = Vec::new();
    for (index, details) in info.iter_file_details().enumerate() {
        // Fișierele de umplutură (BEP 47) doar aliniază bucățile; nu sunt filme.
        if details.attrs().padding {
            continue;
        }
        let name = details.filename.to_pathbuf().to_string_lossy().into_owned();
        files.push(TorrentFile {
            index,
            name,
            len: details.len,
        });
    }
    files
}

/// `hint` e o bucată din numele fișierului, pentru când cel mai mare video nu e
/// filmul căutat (un documentar, alt episod). Fără `hint` câștigă cel mai mare.
pub fn pick_video<'a>(files: &'a [TorrentFile], hint: Option<&str>) -> Option<&'a TorrentFile> {
    let mut best: Option<&TorrentFile> = None;
    for file in files {
        if !is_video(&file.name) {
            continue;
        }
        if let Some(hint) = hint
            && !file.name.contains(hint)
        {
            continue;
        }
        let bigger = match best {
            Some(best) => file.len > best.len,
            None => true,
        };
        if bigger {
            best = Some(file);
        }
    }
    best
}

/// Fișierul cu indexul dat, cum îl numără torrentul (`fileIdx` de la un add-on
/// Stremio, care știe deja ce episod e în care fișier al unui pachet de sezon).
pub fn pick_index(files: &[TorrentFile], index: usize) -> Option<&TorrentFile> {
    files.iter().find(|file| file.index == index)
}

pub(crate) fn is_video(name: &str) -> bool {
    let extension = match Path::new(name).extension() {
        Some(extension) => extension.to_string_lossy().to_lowercase(),
        None => return false,
    };
    VIDEO.contains(&extension.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(index: usize, name: &str, len: u64) -> TorrentFile {
        TorrentFile {
            index,
            name: name.to_string(),
            len,
        }
    }

    #[test]
    fn picks_largest_video_and_skips_other_files() {
        let files = [
            file(0, "poster.jpg", 900),
            file(1, "film_512kb.mp4", 100),
            file(2, "film.MKV", 500),
        ];
        assert_eq!(pick_video(&files, None).map(|f| f.index), Some(2));
    }

    #[test]
    fn index_picks_that_file_even_if_smaller() {
        let files = [file(0, "E01.mp4", 900), file(2, "E04.mp4", 100)];
        assert_eq!(
            pick_index(&files, 2).map(|f| f.name.as_str()),
            Some("E04.mp4")
        );
        assert!(pick_index(&files, 1).is_none());
    }

    #[test]
    fn hint_narrows_the_choice() {
        let files = [file(0, "E01.mp4", 900), file(1, "E04.mp4", 100)];
        assert_eq!(pick_video(&files, Some("E04")).map(|f| f.index), Some(1));
        assert!(pick_video(&files, Some("E09")).is_none());
    }
}
