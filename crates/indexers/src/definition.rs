//! Definiția unei surse, așa cum o scrie un om în JSON (PLAN.md, secțiunea 4).
//! Citim fișierul pas cu pas, câmp cu câmp, ca orice greșeală să fie raportată cu
//! calea exactă (de exemplu „`search.fields.title` lipsește în `exemplu.json`”).

use std::path::Path;

use anyhow::{Context, Result, bail};
use serde_json::{Map, Value};

use crate::fields::{Fields, read_fields};
use crate::{check, read};

/// Versiunea schemei pe care o înțelege acest Noctura. Când formatul se schimbă,
/// crește numărul, iar definițiile vechi rămân citibile sau primesc o eroare clară.
pub const FORMAT: u64 = 1;

/// Ce fel de conținut aduce sursa; aplicația arată sursa doar unde are sens.
#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Video,
    Photo,
}

/// Cum vine răspunsul la căutare: un API JSON sau o pagină HTML.
#[derive(Debug, Clone, PartialEq)]
pub enum Response {
    Json,
    Html,
}

/// O sursă validată, gata de căutat în ea.
#[derive(Debug, Clone)]
pub struct Definition {
    pub id: String,
    pub name: String,
    pub kind: Vec<Kind>,
    /// Adresa căutării, cu `{query}` și, de obicei, `{page}` (paginile încep de la 1).
    pub url: String,
    pub response: Response,
    /// Unde sunt rezultatele: cale JSON (`response.docs`) sau selector CSS (rândurile).
    pub results: String,
    pub fields: Fields,
    /// Șablonul adresei .torrent, cu `{id}`, pentru API-uri care dau doar un ID.
    pub torrent: Option<String>,
}

impl Definition {
    /// Încarcă și validează fișierul; erorile pomenesc doar numele lui, nu calea.
    pub fn load(path: &Path) -> Result<Definition> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("nu pot citi `{}`", path.display()))?;
        let file = match path.file_name() {
            Some(name) => name.to_string_lossy().to_string(),
            None => path.display().to_string(),
        };
        Definition::parse(&text, &file)
    }

    /// Citește o definiție din text; `file` apare în mesajele de eroare.
    pub fn parse(text: &str, file: &str) -> Result<Definition> {
        let root = read::json_object(text, file)?;
        read::reject_unknown(&root, &["format", "id", "name", "kind", "search"], "", file)?;
        read_format(&root, file)?;
        let id = read::required_text(&root, "id", file)?;
        let name = read::required_text(&root, "name", file)?;
        let kind = read_kind(&root, file)?;
        let search = read::required_object(&root, "search", file)?;
        let known = ["url", "response", "results", "fields", "torrent"];
        read::reject_unknown(&search, &known, "search", file)?;
        let definition = Definition {
            id,
            name,
            kind,
            url: read::required_text(&search, "search.url", file)?,
            response: read_response(&search, file)?,
            results: read::required_text(&search, "search.results", file)?,
            fields: read_fields(&search, file)?,
            torrent: read::optional_text(&search, "search.torrent", file)?,
        };
        check::definition(&definition, file)?;
        Ok(definition)
    }
}

fn read_format(root: &Map<String, Value>, file: &str) -> Result<()> {
    let Some(value) = root.get("format") else {
        bail!("`format` lipsește în `{file}`");
    };
    match value.as_u64() {
        Some(FORMAT) => Ok(()),
        Some(other) => bail!(
            "`format` {other} nu e cunoscut în `{file}`: acest Noctura citește doar formatul {FORMAT}"
        ),
        None => bail!("`format` trebuie să fie un număr întreg în `{file}`"),
    }
}

fn read_kind(root: &Map<String, Value>, file: &str) -> Result<Vec<Kind>> {
    let words = read::required_text_list(root, "kind", file)?;
    let mut kinds = Vec::new();
    for (index, word) in words.iter().enumerate() {
        match word.as_str() {
            "video" => kinds.push(Kind::Video),
            "photo" => kinds.push(Kind::Photo),
            _ => bail!("`kind[{index}]` e „{word}” în `{file}`; se poate „video” sau „photo”"),
        }
    }
    Ok(kinds)
}

fn read_response(search: &Map<String, Value>, file: &str) -> Result<Response> {
    let word = read::required_text(search, "search.response", file)?;
    match word.as_str() {
        "json" => Ok(Response::Json),
        "html" => Ok(Response::Html),
        _ => bail!("`search.response` e „{word}” în `{file}`; se poate „json” sau „html”"),
    }
}
