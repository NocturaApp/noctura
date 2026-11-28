//! Cinemeta, add-on-ul oficial de metadate Stremio (PLAN.md, secțiunile 4b și 9):
//! fără cheie API, dă posterul, fundalul, descrierea, genurile, distribuția și
//! episoadele unui titlu după id-ul IMDb. E prima sursă de metadate peste cele de
//! la archive.org; se oprește din rândul „Cinemeta” din „Surse și add-on-uri”.

use noctura_addons::{Addon, Catalog, Manifest, Resource};

pub const NAME: &str = "Cinemeta";
pub const LINK: &str = "https://v3-cinemeta.strem.io/manifest.json";

/// Add-on-ul, fără să-i cerem manifestul: îl știm, iar o cerere în plus la
/// fiecare pornire n-ar aduce nimic nou.
pub fn addon() -> Addon {
    let mut manifest = Manifest {
        id: "com.linvo.cinemeta".to_string(),
        name: NAME.to_string(),
        types: vec!["movie".to_string(), "series".to_string()],
        id_prefixes: Some(vec!["tt".to_string()]),
        ..Manifest::default()
    };
    for name in ["catalog", "meta"] {
        manifest.resources.push(Resource::Name(name.to_string()));
    }
    for kind in ["movie", "series"] {
        manifest.catalogs.push(search_catalog(kind));
    }
    Addon {
        link: LINK.to_string(),
        manifest,
    }
}

/// Catalogul „top” al tipului, cel în care Cinemeta caută după nume.
pub fn search_catalog(kind: &str) -> Catalog {
    let mut catalog = Catalog {
        kind: kind.to_string(),
        id: "top".to_string(),
        ..Catalog::default()
    };
    catalog.extra_supported.push("search".to_string());
    // Cinemeta dă câte 50 de titluri; `skip` aduce paginile următoare.
    catalog.extra_supported.push("skip".to_string());
    catalog
}
