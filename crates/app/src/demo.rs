//! Descărcările din meniu, încă date de demonstrație.

use crate::catalog::Download;

pub fn downloads() -> Vec<Download> {
    vec![
        Download {
            name: "Night of the Living Dead",
            art: "notld",
            progress: 0.62,
            detail: "62% · 4,2 MB/s · 3 min rămase",
        },
        Download {
            name: "Flash Gordon · Cap. 5",
            art: "flash5",
            progress: 0.18,
            detail: "18% · 1,6 MB/s · 9 min rămase",
        },
    ]
}
