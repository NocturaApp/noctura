//! Ce pune în jurnal `NOCTURA_PHOTOS` (`noctura_dev_photos.rs`): albumele, cu rândul de
//! sub nume și câte miniaturi sunt pe disc, și poza deschisă, cu ce scrie lângă ea.

use crate::archive::file_url;
use crate::noctura::Noctura;
use crate::photo_full::{full_key, full_size};
use crate::photos_meta::AlbumMeta;
use crate::photos_words::{album_note, photo_facts, photo_name};
use crate::thumbs::{is_ready, picture_key};

impl Noctura {
    pub fn log_albums(&self) {
        for (index, album) in self.photos.albums.iter().enumerate() {
            let mark = match index == self.photos.album {
                true => "*",
                false => " ",
            };
            let Some(meta) = &album.meta else {
                eprintln!(
                    "noctura: {mark} [{index}] {} „{}”: fără metadate",
                    album.id, album.title
                );
                continue;
            };
            let mut thumbs = 0;
            for photo in &meta.photos {
                if let Some(thumb) = &photo.thumb
                    && is_ready(&picture_key(&file_url(&album.id, thumb)))
                {
                    thumbs += 1;
                }
            }
            eprintln!(
                "noctura: {mark} [{index}] {} „{}” · {} · {} poze, {thumbs} miniaturi pe disc",
                album.id,
                album.title,
                album_note(meta),
                meta.photos.len()
            );
        }
    }

    /// `true` când poza deschisă e pe disc sau descărcarea ei n-a mers.
    pub fn open_photo_settled(&self) -> bool {
        let (Some(album), Some(index)) = (self.photos.current(), self.photos.open) else {
            return true;
        };
        let Some(photo) = self.photos.photos().get(index) else {
            return true;
        };
        let key = full_key(&album.id, &photo.name);
        full_size(&key).is_some() || self.photos.broken.contains(&key)
    }

    pub fn log_open_photo(&self) {
        let (Some(album), Some(index)) = (self.photos.current(), self.photos.open) else {
            return;
        };
        let Some(photo) = self.photos.photos().get(index) else {
            return;
        };
        let key = full_key(&album.id, &photo.name);
        let empty = AlbumMeta::default();
        let meta = album.meta.as_ref().unwrap_or(&empty);
        let pixels = full_size(&key);
        eprintln!(
            "noctura: poza [{index}] „{}” · {} · mare pe disc: {}, în descărcare: {}",
            photo_name(photo),
            photo_facts(meta, photo, pixels),
            pixels.is_some(),
            self.photos.fetching.len()
        );
    }
}
