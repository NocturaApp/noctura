//! Rezultatele dintr-o pagină HTML. `search.results` e selectorul rândurilor, iar
//! fiecare câmp e un selector în rând, urmat de `| text` (textul elementului,
//! implicit) sau `| attr:nume` (un atribut, de exemplu `href`).

use anyhow::{Result, bail};
use scraper::{ElementRef, Html, Selector};

use crate::fields::Fields;
use crate::result::RawRow;

/// Ce luăm din elementul găsit.
#[derive(Debug, PartialEq)]
pub enum Extract {
    Text,
    Attr(String),
}

pub struct FieldSpec {
    pub selector: Selector,
    pub extract: Extract,
}

pub fn selector(css: &str, place: &str, file: &str) -> Result<Selector> {
    let css = css.trim();
    match Selector::parse(css) {
        Ok(selector) => Ok(selector),
        Err(_) => bail!("`{place}` din `{file}` are un selector CSS greșit: „{css}”"),
    }
}

/// „td.name a | text” sau „a.dl | attr:href”.
pub fn field_spec(spec: &str, place: &str, file: &str) -> Result<FieldSpec> {
    let (css, how) = match spec.rsplit_once('|') {
        Some((css, how)) => (css, how.trim()),
        None => (spec, "text"),
    };
    let extract = match how.strip_prefix("attr:") {
        Some(name) if !name.trim().is_empty() => Extract::Attr(name.trim().to_string()),
        Some(_) => bail!("`{place}` din `{file}` are `attr:` fără numele atributului"),
        None if how == "text" => Extract::Text,
        None => bail!(
            "`{place}` din `{file}` se termină cu „| {how}”; se poate „| text” sau „| attr:nume”"
        ),
    };
    Ok(FieldSpec {
        selector: selector(css, place, file)?,
        extract,
    })
}

/// `file` apare doar dacă definiția n-a fost validată; după `Definition::parse`
/// selectorii sunt deja verificați.
pub fn rows(page: &str, results: &str, fields: &Fields, file: &str) -> Result<Vec<RawRow>> {
    let document = Html::parse_document(page);
    let row_selector = selector(results, "search.results", file)?;
    let mut specs = Vec::new();
    for (name, spec) in fields.all() {
        specs.push((
            name,
            field_spec(spec, &format!("search.fields.{name}"), file)?,
        ));
    }
    let mut rows = Vec::new();
    for element in document.select(&row_selector) {
        let mut row = RawRow::default();
        for (name, spec) in &specs {
            if let Some(value) = extract(element, spec) {
                row.set(name, value);
            }
        }
        rows.push(row);
    }
    Ok(rows)
}

fn extract(row: ElementRef, spec: &FieldSpec) -> Option<String> {
    let element = row.select(&spec.selector).next()?;
    let value = match &spec.extract {
        Extract::Text => collapse_spaces(element),
        Extract::Attr(name) => element.value().attr(name)?.trim().to_string(),
    };
    if value.is_empty() { None } else { Some(value) }
}

/// Textul din HTML vine cu rânduri noi și spații de indentare; păstrăm doar cuvintele.
fn collapse_spaces(element: ElementRef) -> String {
    let mut words = Vec::new();
    for piece in element.text() {
        for word in piece.split_whitespace() {
            words.push(word);
        }
    }
    words.join(" ")
}
