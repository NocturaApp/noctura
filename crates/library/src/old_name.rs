//! Aplicația s-a numit întâi Swell, iar datele stăteau în
//! `~/Library/Application Support/Swell`. La prima pornire ca Noctura mutăm
//! folderul vechi în cel nou, ca istoricul, profilurile, gusturile și setările să
//! rămână. O mutare (`rename`) pe același disc e instantă și nu copiază nimic.

use std::path::Path;

/// Mută folderul vechi din folderul de date al sistemului, dacă e cazul.
/// Aplicația și `noctura-server` o cheamă primele, înainte să deschidă vreun fișier.
pub fn move_old_data() {
    if let Some(data) = dirs::data_dir() {
        move_old_folder(&data);
    }
}

/// Mutăm doar dacă cel nou lipsește: altfel l-am suprascrie pe cel bun.
pub fn move_old_folder(data: &Path) {
    let old = data.join("Swell");
    let new = data.join("Noctura");
    if !old.is_dir() || new.exists() {
        return;
    }
    match std::fs::rename(&old, &new) {
        Ok(()) => eprintln!(
            "noctura: datele lui Swell au fost mutate în {}",
            new.display()
        ),
        Err(error) => eprintln!("noctura: nu am putut muta {}: {error}", old.display()),
    }
}

#[cfg(test)]
mod tests {
    use super::move_old_folder;

    #[test]
    fn the_old_folder_moves_once_and_never_overwrites() {
        let data = std::env::temp_dir().join(format!("noctura-old-name-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        std::fs::create_dir_all(data.join("Swell")).unwrap();
        std::fs::write(data.join("Swell").join("taste.json"), "{}").unwrap();
        move_old_folder(&data);
        assert!(data.join("Noctura").join("taste.json").exists());
        assert!(!data.join("Swell").exists());
        // Un Swell vechi apărut din nou nu atinge datele noi.
        std::fs::create_dir_all(data.join("Swell")).unwrap();
        move_old_folder(&data);
        assert!(data.join("Swell").exists());
        assert!(data.join("Noctura").join("taste.json").exists());
        let _ = std::fs::remove_dir_all(&data);
    }
}
