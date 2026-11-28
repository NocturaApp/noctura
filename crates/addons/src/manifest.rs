//! `manifest.json`: cum se numește add-on-ul, ce știe să facă (`resources`), pentru
//! ce tipuri (`movie`, `series`…), ce cataloage are și ce id-uri înțelege
//! (`idPrefixes`, de obicei `tt`, adică IMDb). Câmpurile lipsă iau valori goale;
//! ce e obligatoriu verifică `parse_manifest`.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Manifest {
    pub id: String,
    pub version: String,
    pub name: String,
    pub description: String,
    pub logo: Option<String>,
    pub types: Vec<String>,
    pub resources: Vec<Resource>,
    pub catalogs: Vec<Catalog>,
    /// `None` înseamnă orice id.
    pub id_prefixes: Option<Vec<String>>,
    pub behavior_hints: ManifestHints,
}

/// Add-on-ul are o pagină de setări (`configurable`) și poate fără ea nici nu
/// merge (`configurationRequired`, de exemplu cere o cheie de cont); atunci
/// linkul din liste nu ajunge, omul trebuie să-l facă pe pagina add-on-ului.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ManifestHints {
    pub configurable: bool,
    pub configuration_required: bool,
}

/// O resursă e fie doar numele („stream”), fie numele cu tipurile și prefixele ei,
/// care le înlocuiesc pe cele din manifest.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Resource {
    Name(String),
    Full(ResourceFull),
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ResourceFull {
    pub name: String,
    pub types: Option<Vec<String>>,
    pub id_prefixes: Option<Vec<String>>,
}

/// Un catalog: un rând de titluri, eventual cu căutare (`extra` cu `search`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Catalog {
    #[serde(rename = "type")]
    pub kind: String,
    pub id: String,
    pub name: Option<String>,
    pub extra: Vec<Extra>,
    /// Forma veche a lui `extra`, doar numele; unele add-on-uri o folosesc încă.
    pub extra_supported: Vec<String>,
    pub extra_required: Vec<String>,
}

/// Un parametru al catalogului: `search`, `skip`, `genre`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Extra {
    pub name: String,
    pub is_required: bool,
    pub options: Vec<String>,
}
