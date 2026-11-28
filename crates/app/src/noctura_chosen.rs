//! Varianta aleasă de om, ținută minte per titlu în bibliotecă (PLAN.md, 4c):
//! un click pe o variantă din detalii o scrie (dacă nu e chiar cea a lui Noctura),
//! iar „Redă” o caută data viitoare printre variantele venite de la add-on-uri. Dacă add-on-ul n-o mai dă, „Redă”
//! alege din nou singur. Fără bibliotecă, alegerea ține doar până la click.

use crate::history::source_of;
use crate::noctura::Noctura;
use crate::pick_group::key;
use crate::versions::Version;

impl Noctura {
    /// `None` uită alegerea: titlul se întoarce la alegerea automată. Un click pe
    /// varianta pe care ar alege-o oricum Noctura nu e o alegere: ținută minte,
    /// titlul ar rămâne legat de ea și când Noctura ar găsi mai târziu una mai bună.
    /// Așa ajunsese un film de 13 GB „ales de tine” lângă unul de 2 GB cu 100 de seederi.
    pub fn remember_choice(&self, version: Option<&Version>) {
        let (Some(library), Some(state)) = (&self.library, &self.details) else {
            return;
        };
        let item = &state.details.item;
        let source = source_of(item);
        let wanted = version.map(|version| key(&version.play));
        let done = match wanted {
            Some(wanted) if state.versions.best.as_ref() != Some(&wanted) => {
                library.choose_version(source, &item.id, &wanted)
            }
            _ => library.forget_version(source, &item.id),
        };
        if let Err(error) = done {
            eprintln!("noctura: nu pot ține minte varianta aleasă: {error:#}");
        }
    }

    /// Cheia variantei alese pentru titlul deschis, dacă omul a ales una.
    pub fn chosen_key(&self) -> Option<String> {
        let (library, state) = (self.library.as_ref()?, self.details.as_ref()?);
        let item = &state.details.item;
        match library.chosen_version(source_of(item), &item.id) {
            Ok(found) => found,
            Err(error) => {
                eprintln!("noctura: nu pot citi varianta aleasă: {error:#}");
                None
            }
        }
    }

    /// Varianta aleasă, dacă e printre cele venite acum de la add-on-uri.
    pub fn chosen_version(&self) -> Option<Version> {
        let wanted = self.chosen_key()?;
        for version in &self.details.as_ref()?.versions.list {
            if key(&version.play) == wanted {
                return Some(version.clone());
            }
        }
        None
    }
}
