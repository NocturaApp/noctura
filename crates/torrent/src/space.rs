//! Spațiul liber de pe discul cache-ului. librqbit nu verifică singur dacă un film
//! încape: ar descărca până când scrierea pe disc eșuează, iar playerul ar aștepta
//! la nesfârșit bucăți care nu mai vin. De aceea motorul refuză din start un film
//! care nu încape, cu o eroare pe care aplicația o recunoaște și o explică.

use std::fmt;
use std::path::Path;

/// Cât lăsăm mereu liber pe disc, pentru sistem și pentru celelalte aplicații.
pub const RESERVE: u64 = 1024 * 1024 * 1024;

/// „Nu e loc pe disc pentru film.” E un tip separat, nu un simplu text, ca
/// aplicația s-o poată deosebi de celelalte erori (vezi `NoSpace::is`).
#[derive(Debug)]
pub struct NoSpace {
    /// Octeți liberi acum pe disc.
    pub free: u64,
    /// Octeți care mai lipsesc din film.
    pub missing: u64,
}

impl fmt::Display for NoSpace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "nu e loc pe disc: liber {} MB, filmul mai are nevoie de {} MB plus {} MB rezervă",
            self.free / MB,
            self.missing / MB,
            RESERVE / MB
        )
    }
}

impl std::error::Error for NoSpace {}

impl NoSpace {
    /// Eroarea venită de la `Engine::open` e una de spațiu?
    pub fn is(error: &anyhow::Error) -> bool {
        error.downcast_ref::<NoSpace>().is_some()
    }
}

const MB: u64 = 1024 * 1024;

/// Octeții liberi pe discul folderului; `None` dacă sistemul nu ne spune.
pub fn free_bytes(folder: &Path) -> Option<u64> {
    match fs4::available_space(folder) {
        Ok(free) => Some(free),
        Err(error) => {
            eprintln!("noctura-torrent: nu aflu spațiul liber din {folder:?}: {error}");
            None
        }
    }
}

/// Încape un film căruia îi mai lipsesc `missing` octeți? Dacă nu aflăm spațiul
/// liber, îl lăsăm să pornească: mai bine un film decât un refuz fără motiv.
pub fn check_room(folder: &Path, missing: u64) -> Result<(), NoSpace> {
    let Some(free) = free_bytes(folder) else {
        return Ok(());
    };
    match fits(free, missing) {
        true => Ok(()),
        false => Err(NoSpace { free, missing }),
    }
}

/// Un film descărcat deja tot nu mai scrie nimic, deci pornește oricât de plin e discul.
fn fits(free: u64, missing: u64) -> bool {
    missing == 0 || free >= missing.saturating_add(RESERVE)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GB: u64 = 1024 * MB;

    #[test]
    fn keeps_a_reserve_free() {
        assert!(fits(5 * GB, 2 * GB));
        assert!(!fits(5 * GB, 4 * GB + 1));
        // Sub rezervă nu mai pornește nicio descărcare, oricât de mică.
        assert!(!fits(GB / 2, 1));
        // Un film descărcat deja tot pornește și pe un disc aproape plin.
        assert!(fits(GB / 2, 0));
    }

    #[test]
    fn the_app_recognizes_the_error() {
        let error = anyhow::Error::new(NoSpace {
            free: 0,
            missing: 1,
        });
        assert!(NoSpace::is(&error));
        assert!(!NoSpace::is(&anyhow::anyhow!("altceva")));
    }
}
