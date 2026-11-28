//! Linkul unui add-on, așa cum îl lipește omul („stremio://…”, cu sau fără
//! „/manifest.json”), și adresele făcute din el.

#![no_main]

use libfuzzer_sys::fuzz_target;
use noctura_addons::{base_of, manifest_url};

fuzz_target!(|data: &[u8]| {
    let Ok(link) = std::str::from_utf8(data) else {
        return;
    };
    if let Ok(url) = manifest_url(link) {
        let _ = base_of(&url);
    }
});
