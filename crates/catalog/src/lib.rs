//! Broker catalogue: declarative YAML playbooks with mandatory provenance.

mod playbook;

pub use playbook::{Catalog, CatalogError, LegalBasis, Method, Playbook, Provenance};
