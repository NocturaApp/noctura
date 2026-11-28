//! Pe ce disc stau filmele, pentru rândul „Liber pe …” din fila „Stocare”. Fără
//! numele discului, cu folderul pe un HDD extern, omul credea că cifra liberă e
//! de pe Mac (sau invers). Pe macOS, discurile externe apar sub `/Volumes/<nume>`.

use std::path::{Component, Path};

/// Numele discului extern („One Touch”), sau `None` pentru discul Mac-ului.
pub fn external_disk(folder: &Path) -> Option<String> {
    let mut parts = folder.components();
    if parts.next() != Some(Component::RootDir) {
        return None;
    }
    match parts.next() {
        Some(Component::Normal(first)) if first == "Volumes" => match parts.next() {
            Some(Component::Normal(name)) => Some(name.to_string_lossy().to_string()),
            _ => None,
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_only_external_disks() {
        let hdd = Path::new("/Volumes/One Touch/Movies_Cache");
        assert_eq!(external_disk(hdd), Some("One Touch".to_string()));
        let mac = Path::new("/Users/eu/Library/Application Support/Noctura/cache");
        assert_eq!(external_disk(mac), None);
        assert_eq!(external_disk(Path::new("/Volumes")), None);
    }
}
