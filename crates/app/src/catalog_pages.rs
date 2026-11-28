//! O pagină din cataloagele de răsfoit ale add-on-urilor, pentru ecranele Filme și
//! Seriale. Prima pagină vine din toate cataloagele; următoarele (`skip=50`, …)
//! doar din cele care spun că știu să sară, cum e Cinemeta. Așa ecranele pot
//! aduce titluri noi pe măsură ce omul derulează, fără să le ceară pe toate odată.

use noctura_addons::{Addon, Catalog, Preview};

/// Ce a adus o pagină. `step` e cât a dat cel mai lung catalog: cu atât sare
/// pagina următoare; 0 înseamnă că nu mai e nimic de adus.
pub struct Page {
    pub previews: Vec<Preview>,
    pub step: usize,
    /// Măcar un catalog a răspuns (sau n-a fost niciunul de întrebat).
    pub answered: bool,
}

pub async fn browse_page(
    http: &reqwest::Client,
    addons: &[Addon],
    kind: &str,
    skip: usize,
) -> Page {
    let mut page = Page {
        previews: Vec::new(),
        step: 0,
        answered: true,
    };
    let mut asked = 0;
    let mut failed = 0;
    for addon in addons {
        for catalog in addon.manifest.browse_catalogs(kind) {
            if skip > 0 && !pages(&catalog) {
                continue;
            }
            asked += 1;
            match addon.catalog(http, &catalog, &extra(skip)).await {
                Ok(previews) => {
                    page.step = page.step.max(previews.len());
                    page.previews.extend(previews);
                }
                Err(error) => {
                    failed += 1;
                    eprintln!("noctura: {}: {error:#}", addon.manifest.name);
                }
            }
        }
    }
    page.answered = asked == 0 || failed < asked;
    page
}

/// Prima pagină se cere fără `skip`, ca la add-on-urile care nu-l știu.
fn extra(skip: usize) -> Vec<(String, String)> {
    match skip {
        0 => Vec::new(),
        _ => vec![("skip".to_string(), skip.to_string())],
    }
}

fn pages(catalog: &Catalog) -> bool {
    let old = catalog.extra_supported.iter().any(|name| name == "skip");
    old || catalog.extra.iter().any(|extra| extra.name == "skip")
}
