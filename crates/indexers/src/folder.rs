//! Toate definițiile dintr-un folder (`indexers/`, PLAN.md, secțiunea 2). O
//! definiție greșită nu le oprește pe celelalte: aplicația le folosește pe cele bune
//! și îi arată utilizatorului erorile.

use std::path::Path;

use anyhow::{Result, anyhow};

use crate::definition::Definition;

/// Definițiile bune, în ordinea numelui de fișier, și erorile celor stricate.
pub fn load_folder(folder: &Path) -> Result<(Vec<Definition>, Vec<anyhow::Error>)> {
    let mut paths = Vec::new();
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        if path
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            paths.push(path);
        }
    }
    paths.sort();
    let mut definitions: Vec<Definition> = Vec::new();
    let mut errors = Vec::new();
    for path in paths {
        let definition = match Definition::load(&path) {
            Ok(definition) => definition,
            Err(error) => {
                errors.push(error);
                continue;
            }
        };
        // Două surse cu același `id` s-ar amesteca în istoric și în statistici.
        if definitions.iter().any(|known| known.id == definition.id) {
            errors.push(anyhow!(
                "`{}` are același `id` („{}”) ca altă sursă",
                path.display(),
                definition.id
            ));
            continue;
        }
        definitions.push(definition);
    }
    Ok((definitions, errors))
}
