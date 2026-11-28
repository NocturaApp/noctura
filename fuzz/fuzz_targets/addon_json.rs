//! Răspunsurile unui add-on Stremio: manifest, catalog, detalii, variante și
//! subtitrări. Oricine poate face un add-on, deci JSON-ul vine dintr-o sursă străină.
//! Pe lângă citire, chemăm și funcțiile pe care le folosește aplicația pe rezultat.

#![no_main]

use libfuzzer_sys::fuzz_target;
use noctura_addons::{parse_catalog, parse_manifest, parse_meta, parse_streams, parse_subtitles};

fuzz_target!(|data: &[u8]| {
    let Ok(body) = std::str::from_utf8(data) else {
        return;
    };
    let _ = parse_manifest(body);
    let _ = parse_catalog(body);
    let _ = parse_subtitles(body);
    if let Ok(streams) = parse_streams(body) {
        for stream in streams {
            let _ = stream.play();
            let _ = stream.label();
        }
    }
    if let Ok(meta) = parse_meta(body) {
        let _ = meta.year();
        let _ = meta.minutes();
        let _ = meta.genre_list();
        let _ = meta.cast_list();
        let _ = meta.directors();
    }
});
