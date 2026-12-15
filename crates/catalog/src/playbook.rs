use std::fmt;
use std::path::{Path, PathBuf};

use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum LegalBasis {
    #[serde(rename = "gdpr_art_15")]
    GdprArt15,
    #[serde(rename = "gdpr_art_17")]
    GdprArt17,
    #[serde(rename = "gdpr_art_21")]
    GdprArt21,
    #[serde(rename = "ccpa_delete")]
    CcpaDelete,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Method {
    Email { address: String },
    WebForm { url: String },
    Pec { address: String },
}

/// Where the procedure came from and under which licence it may be redistributed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Provenance {
    pub source_url: String,
    pub licence_spdx: String,
    pub retrieved_on: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Playbook {
    pub id: String,
    pub name: String,
    pub jurisdictions: Vec<String>,
    pub methods: Vec<Method>,
    pub legal_basis: LegalBasis,
    pub response_deadline_days: u16,
    pub provenance: Provenance,
}

#[derive(Debug)]
pub enum CatalogError {
    Parse(serde_yaml_ng::Error),
    Invalid {
        field: &'static str,
        reason: String,
    },
    Io(std::io::Error),
    /// Wraps any error with the playbook file it came from.
    InFile {
        path: PathBuf,
        source: Box<CatalogError>,
    },
}

impl fmt::Display for CatalogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CatalogError::Parse(e) => write!(f, "{e}"),
            CatalogError::Invalid { field, reason } => write!(f, "invalid `{field}`: {reason}"),
            CatalogError::Io(e) => write!(f, "io error: {e}"),
            CatalogError::InFile { path, source } => write!(f, "{}: {source}", path.display()),
        }
    }
}

impl std::error::Error for CatalogError {}

fn invalid(field: &'static str, reason: &str) -> CatalogError {
    CatalogError::Invalid {
        field,
        reason: reason.to_owned(),
    }
}

impl Playbook {
    pub fn from_yaml(yaml: &str) -> Result<Playbook, CatalogError> {
        let p: Playbook = serde_yaml_ng::from_str(yaml).map_err(CatalogError::Parse)?;
        p.validate()?;
        Ok(p)
    }

    fn validate(&self) -> Result<(), CatalogError> {
        if self.id.trim().is_empty() {
            return Err(invalid("id", "must not be blank"));
        }
        if self.jurisdictions.is_empty() {
            return Err(invalid("jurisdictions", "at least one required"));
        }
        if self.methods.is_empty() {
            return Err(invalid("methods", "at least one required"));
        }
        for m in &self.methods {
            match m {
                Method::WebForm { url } if !url.starts_with("https://") => {
                    return Err(invalid("methods.url", "web form must use https://"));
                }
                Method::Email { address } | Method::Pec { address } if !address.contains('@') => {
                    return Err(invalid("methods.address", "not an email address"));
                }
                _ => {}
            }
        }
        let p = &self.provenance;
        if p.source_url.trim().is_empty() || p.licence_spdx.trim().is_empty() {
            return Err(invalid(
                "provenance",
                "source_url and licence_spdx are required",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct Catalog {
    pub playbooks: Vec<Playbook>,
}

impl Catalog {
    /// Loads every `*.yaml` file in `dir` (not recursive), sorted by file name.
    pub fn load_dir(dir: &Path) -> Result<Catalog, CatalogError> {
        let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
            .map_err(CatalogError::Io)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(CatalogError::Io)?
            .into_iter()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "yaml"))
            .collect();
        files.sort();
        let mut playbooks = Vec::new();
        for path in files {
            let wrap = |e| CatalogError::InFile {
                path: path.clone(),
                source: Box::new(e),
            };
            let text = std::fs::read_to_string(&path).map_err(|e| wrap(CatalogError::Io(e)))?;
            playbooks.push(Playbook::from_yaml(&text).map_err(wrap)?);
        }
        Ok(Catalog { playbooks })
    }

    pub fn by_jurisdiction(&self, code: &str) -> Vec<&Playbook> {
        self.playbooks
            .iter()
            .filter(|p| p.jurisdictions.iter().any(|j| j.eq_ignore_ascii_case(code)))
            .collect()
    }
}
