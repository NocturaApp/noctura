//! O definiție de sursă (`indexers/*.json`). Omul poate adăuga definiții de oriunde,
//! deci și una stricată trebuie să dea doar o eroare.

#![no_main]

use libfuzzer_sys::fuzz_target;
use noctura_indexers::Definition;

fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data) {
        let _ = Definition::parse(text, "fuzz.json");
    }
});
