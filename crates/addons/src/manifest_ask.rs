//! Întrebări despre un manifest: are add-on-ul o resursă, o servește pentru
//! tipul și id-ul ăsta, care cataloage se pot căuta. Le folosește aplicația ca să
//! nu trimită cereri unui add-on care oricum n-ar ști să răspundă.

use crate::manifest::{Catalog, Manifest, Resource};

impl Manifest {
    /// Numele resurselor, în ordinea din manifest: „catalog”, „meta”, „stream”.
    pub fn resource_names(&self) -> Vec<String> {
        let mut names = Vec::new();
        for resource in &self.resources {
            match resource {
                Resource::Name(name) => names.push(name.clone()),
                Resource::Full(full) => names.push(full.name.clone()),
            }
        }
        names
    }

    pub fn has(&self, resource: &str) -> bool {
        self.resource_names().iter().any(|name| name == resource)
    }

    /// `serves("stream", "movie", "tt0063350")`: add-on-ul știe să răspundă?
    pub fn serves(&self, resource: &str, kind: &str, id: &str) -> bool {
        for entry in &self.resources {
            let (types, prefixes) = match entry {
                Resource::Name(name) if name == resource => {
                    (&self.types, self.id_prefixes.as_ref())
                }
                Resource::Full(full) if full.name == resource => (
                    full.types.as_ref().unwrap_or(&self.types),
                    full.id_prefixes.as_ref().or(self.id_prefixes.as_ref()),
                ),
                _ => continue,
            };
            if types.iter().any(|known| known == kind) && prefix_fits(prefixes, id) {
                return true;
            }
        }
        false
    }

    /// Cataloagele în care se poate căuta doar după text.
    pub fn search_catalogs(&self) -> Vec<Catalog> {
        let mut found = Vec::new();
        for catalog in &self.catalogs {
            if catalog.searchable() {
                found.push(catalog.clone());
            }
        }
        found
    }

    /// Cataloagele de tipul dat care se pot răsfoi fără nimic (fără căutare, fără gen).
    pub fn browse_catalogs(&self, kind: &str) -> Vec<Catalog> {
        let mut found = Vec::new();
        for catalog in &self.catalogs {
            if catalog.kind == kind && catalog.browsable() {
                found.push(catalog.clone());
            }
        }
        found
    }
}

impl Catalog {
    /// Nu cere niciun parametru: `catalog/{tip}/{id}.json` răspunde singur.
    pub fn browsable(&self) -> bool {
        let required = self.extra.iter().any(|extra| extra.is_required);
        !required && self.extra_required.is_empty()
    }

    /// Are `search` și nu cere altceva obligatoriu (un gen, de exemplu).
    pub fn searchable(&self) -> bool {
        let mut search = self.extra_supported.iter().any(|name| name == "search");
        for extra in &self.extra {
            if extra.name == "search" {
                search = true;
            } else if extra.is_required {
                return false;
            }
        }
        for name in &self.extra_required {
            if name != "search" {
                return false;
            }
        }
        search
    }
}

fn prefix_fits(prefixes: Option<&Vec<String>>, id: &str) -> bool {
    let Some(prefixes) = prefixes else {
        return true;
    };
    prefixes
        .iter()
        .any(|prefix| id.starts_with(prefix.as_str()))
}
