//! O sursă de redare din `stream/{type}/{id}.json`. Poate fi un torrent (`infoHash`
//! cu `fileIdx` și trackere în `sources`), un link HTTP direct (`url`) sau doar o
//! trimitere spre alt loc (`externalUrl`, `ytId`), pe care o arătăm, dar n-o redăm.

use serde::{Deserialize, Serialize};

use crate::magnet::magnet;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Stream {
    /// De obicei calitatea sau numele add-on-ului („1080p”).
    pub name: Option<String>,
    /// Mai multe rânduri: mărimea, sursa; vechiul nume al lui `description`.
    pub title: Option<String>,
    pub description: Option<String>,
    pub info_hash: Option<String>,
    pub file_idx: Option<usize>,
    /// `tracker:udp://…` și `dht:…`, pentru torrent.
    pub sources: Vec<String>,
    pub url: Option<String>,
    pub external_url: Option<String>,
    pub yt_id: Option<String>,
    pub behavior_hints: Hints,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Hints {
    /// Numele fișierului din torrent, când add-on-ul îl știe.
    pub filename: Option<String>,
    pub binge_group: Option<String>,
}

/// Ce se poate face cu o sursă.
#[derive(Clone, Debug, PartialEq)]
pub enum Play {
    Torrent {
        magnet: String,
        file_idx: Option<usize>,
        filename: Option<String>,
    },
    /// Un link pe care îl citește direct playerul.
    Url(String),
    /// O pagină de deschis în browser; Noctura n-o redă.
    External(String),
}

impl Stream {
    /// `None` pentru o sursă fără nimic de redat sau de deschis.
    pub fn play(&self) -> Option<Play> {
        if let Some(hash) = &self.info_hash {
            return Some(Play::Torrent {
                magnet: magnet(hash, &self.sources, self.behavior_hints.filename.as_deref()),
                file_idx: self.file_idx,
                filename: self.behavior_hints.filename.clone(),
            });
        }
        if let Some(url) = &self.url
            && is_web(url)
        {
            return Some(Play::Url(url.clone()));
        }
        if let Some(url) = &self.external_url
            && is_web(url)
        {
            return Some(Play::External(url.clone()));
        }
        let id = self.yt_id.as_ref()?;
        Some(Play::External(format!(
            "https://www.youtube.com/watch?v={id}"
        )))
    }

    /// Un rând pentru listă: numele și descrierea, fără rânduri noi.
    pub fn label(&self) -> String {
        let mut parts = Vec::new();
        for text in [&self.name, &self.description, &self.title]
            .into_iter()
            .flatten()
        {
            let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
            if !line.is_empty() && !parts.contains(&line) {
                parts.push(line);
            }
        }
        parts.join(" · ")
    }
}

/// Doar linkuri web. Playerul și sistemul ar deschide și `file://` sau un dosar din
/// rețea, iar un add-on rău intenționat ar ajunge așa la fișierele omului.
fn is_web(url: &str) -> bool {
    let url = url.trim_start().to_lowercase();
    url.starts_with("https://") || url.starts_with("http://")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_url(url: &str) -> Option<Play> {
        let stream = Stream {
            url: Some(url.to_string()),
            ..Stream::default()
        };
        stream.play()
    }

    #[test]
    fn only_web_links_are_played() {
        assert!(with_url("https://example.org/film.mp4").is_some());
        assert!(with_url("HTTP://example.org/film.mp4").is_some());
        assert!(with_url("file:///etc/passwd").is_none());
        assert!(with_url("smb://server/film.mkv").is_none());
        assert!(with_url("edl://file.mkv").is_none());
    }
}
