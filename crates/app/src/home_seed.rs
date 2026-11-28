//! Numărul cu care Acasă se amestecă altfel la fiecare pornire (`home_mix.rs`).
//! Ora pornirii ajunge: nu trebuie să fie greu de ghicit, doar diferit.

use std::time::{SystemTime, UNIX_EPOCH};

pub fn new_seed() -> u64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(since) => since.as_secs() / 7 + since.subsec_millis() as u64,
        Err(_) => 0,
    }
}
