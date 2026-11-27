//! Date de demonstrație pentru partea de jos a ferestrei de detalii: sursele
//! găsite pentru titlu și „Mai multe ca acesta”.

use crate::catalog::{Similar, Version};
use crate::demo_details::about;

/// Sursele găsite pentru titlu. Prima e cea aleasă automat: cea mai rapidă.
pub fn versions() -> Vec<Version> {
    vec![
        version(
            "1080p",
            "Internet Archive",
            "412 seederi · 6,8 MB/s · 1,1 GB",
            "Cea mai rapidă",
            0x4FD1C5,
        ),
        version(
            "1080p",
            "[Add-on de stream-uri]",
            "96 seederi · 2,1 MB/s · 1,3 GB",
            "",
            0x8A93AA,
        ),
        version(
            "4K",
            "[Add-on de stream-uri]",
            "38 seederi · 1,2 MB/s · 4,6 GB",
            "Prea lentă pentru 4K",
            0xF5C46B,
        ),
        version(
            "720p",
            "Internet Archive",
            "220 seederi · 5,9 MB/s · 540 MB",
            "",
            0x8A93AA,
        ),
    ]
}

fn version(
    quality: &'static str,
    source: &'static str,
    detail: &'static str,
    tag: &'static str,
    tag_color: u32,
) -> Version {
    Version {
        quality,
        source,
        detail,
        tag,
        tag_color,
    }
}

/// Până la șase animații Blender Studio, fără titlul deschis acum.
pub fn similar(name: &str) -> Vec<Similar> {
    let all = [
        ("Spring", "2019 · 8 min", "spring"),
        ("Cosmos Laundromat", "2015 · 12 min", "cosmos"),
        ("Big Buck Bunny", "2008 · 10 min", "bunny"),
        ("Elephants Dream", "2006 · 11 min", "elephants"),
        ("Tears of Steel", "2012 · 12 min", "tears"),
        ("Charge", "2022 · 4 min", "charge"),
        ("Sprite Fright", "2021 · 10 min", "sprite"),
    ];
    let mut list = Vec::new();
    for (other, meta, art) in all {
        if other != name && list.len() < 6 {
            let about = about(other);
            list.push(Similar {
                name: other,
                meta,
                art,
                about,
            });
        }
    }
    list
}
