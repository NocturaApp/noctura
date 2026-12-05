//! Ce pune în jurnal `NOCTURA_OPEN_FIRST` despre fereastra de detalii: exact ce ar
//! vedea omul pe ecran (anul, durata, licența, fișierul), ca să se poată verifica
//! fără să privești ecranul.

use crate::size_text::size_text;
use crate::details_facts::details_facts;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::title_meta::meta_line;

impl Noctura {
    /// `true` după ce metadatele s-au terminat de încărcat (cu sau fără succes).
    pub fn log_details(&self) -> bool {
        let Some(state) = &self.details else {
            return false;
        };
        let d = &state.details;
        if !d.loaded {
            return false;
        }
        let Some(meta) = &d.meta else {
            eprintln!("noctura: detalii {}: fără metadate", d.item.id);
            return true;
        };
        eprintln!(
            "noctura: detalii {}: „{}” · {}",
            d.item.id,
            meta.title,
            meta_line(meta)
        );
        for (label, value) in details_facts(d) {
            eprintln!("noctura:   {}: {value}", tr(label));
        }
        if let Some(video) = &meta.video {
            eprintln!(
                "noctura:   fișier: {} · {}",
                video.name,
                size_text(video.size)
            );
        }
        let about: String = meta.about.chars().take(160).collect();
        eprintln!("noctura:   despre: {about}");
        eprintln!("noctura:   asemănătoare: {}", state.related.len());
        eprintln!(
            "noctura:   stremio: {:?} {:?}, fundal: {:?}",
            meta.stremio_kind, meta.stremio_id, meta.background
        );
        true
    }

    /// `true` după ce au răspuns add-on-urile de stream-uri; le pune pe toate în jurnal.
    pub fn log_versions(&self) -> bool {
        let Some(state) = &self.details else {
            return false;
        };
        let versions = &state.versions;
        if versions.loading {
            return false;
        }
        eprintln!(
            "noctura: variante pentru {:?} (din {} add-on-uri): {}",
            versions.asked_for,
            versions.asked,
            versions.list.len()
        );
        for version in &versions.list {
            eprintln!(
                "noctura:   [{}] {} → {:?}",
                version.addon, version.label, version.play
            );
        }
        eprintln!("noctura:   aleasă de tine: {:?}", versions.chosen);
        true
    }
}
