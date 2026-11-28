//! Rândurile de pe Acasă, din `indexers/home/rows.json`: fiecare rând e un nume
//! și o căutare într-o sursă. Stau într-un fișier, nu în cod, ca un rând nou să
//! fie o linie de JSON, la fel ca o sursă nouă în `indexers/`. Tot aici e forma
//! titlurilor unui rând, pe care o ținem și pe disc (`home_disk.rs`).

use anyhow::{Result, bail};
use noctura_indexers::SearchResult;
use serde::{Deserialize, Serialize};

use crate::lang::{Lang, current};
use crate::lang_find::find_text;

/// Câte titluri are un rând; mai multe nu se văd fără mult derulat.
pub const ROW_MOST: usize = 20;

#[derive(Deserialize)]
pub struct RowsFile {
    pub format: u32,
    /// `id`-ul sursei din `indexers/` în care caută rândurile.
    pub source: String,
    /// Căutările sugerate pe ecranul Căutare.
    pub hints: Vec<String>,
    pub rows: Vec<RowDef>,
}

#[derive(Clone, Deserialize)]
pub struct RowDef {
    /// Cheia rândului în cache-ul de pe disc.
    pub id: String,
    pub title: RowTitle,
    pub query: String,
}

/// Numele rândului în română și engleză; vin din fișier, deci nu trec prin `tr()`.
/// Celelalte limbi îl traduc din română, din tabelele lor, sau rămân la engleză.
#[derive(Clone, Deserialize)]
pub struct RowTitle {
    pub ro: String,
    pub en: String,
}

impl RowTitle {
    pub fn current(&self) -> String {
        match current() {
            Lang::Ro => self.ro.clone(),
            Lang::En => self.en.clone(),
            other => find_text(other, &self.ro).unwrap_or_else(|| self.en.clone()),
        }
    }
}

/// Un titlu dintr-un rând: doar cât trebuie pentru card.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RowItem {
    pub id: String,
    pub title: String,
    pub year: Option<u32>,
}

pub fn parse_rows(text: &str) -> Result<RowsFile> {
    let file: RowsFile = serde_json::from_str(text)?;
    if file.format != 1 {
        bail!(
            "rows.json are formatul {}, iar Noctura îl știe doar pe 1",
            file.format
        );
    }
    Ok(file)
}

/// Rezultatele unei căutări ca titluri de rând: doar cele cu identificator, fără
/// dubluri, cel mult `most`.
pub fn row_items(results: &[SearchResult], most: usize) -> Vec<RowItem> {
    let mut items: Vec<RowItem> = Vec::new();
    for result in results {
        let Some(id) = &result.id else {
            continue;
        };
        if items.len() >= most || items.iter().any(|item| &item.id == id) {
            continue;
        }
        items.push(RowItem {
            id: id.clone(),
            title: result.title.clone(),
            year: result.year,
        });
    }
    items
}
