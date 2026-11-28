//! Teste pentru desfacerea rândului unei variante (`version_look.rs`).

use crate::version_look::{Look, look};

#[test]
fn torrentio_row() {
    let label = "Torrentio 4k DV | HDR10+ · Film.2026.2160p.mkv 👤 1216 💾 26.28 GB ⚙️ ThePirateBay Multi Audio / 🇬🇧 / 🇮🇹";
    let expected = Look {
        quality: "4K DV · HDR10+".to_string(),
        file: "Film.2026.2160p.mkv".to_string(),
        seeders: "1216".to_string(),
        size: "26.28 GB".to_string(),
        provider: "ThePirateBay".to_string(),
        flags: vec!["🇬🇧".to_string(), "🇮🇹".to_string()],
        extra: "Multi Audio".to_string(),
    };
    assert_eq!(look(label, "Torrentio"), expected);
}

/// Un add-on fără semnele lui Torrentio: totul rămâne la fișier.
#[test]
fn plain_row() {
    let found = look("1080p · Sintel full movie", "Blender");
    assert_eq!(found.quality, "1080p");
    assert_eq!(found.file, "Sintel full movie");
    assert!(found.seeders.is_empty() && found.flags.is_empty());
}
