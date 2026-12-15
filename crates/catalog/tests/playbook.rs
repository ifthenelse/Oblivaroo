use oblivaroo_catalog::{Catalog, CatalogError, Method, Playbook};
use std::path::Path;

const GOOD: &str = include_str!("../../../playbooks/example-broker.yaml");

fn err(yaml: &str) -> String {
    Playbook::from_yaml(yaml).unwrap_err().to_string()
}

#[test]
fn example_broker_parses() {
    let p = Playbook::from_yaml(GOOD).unwrap();
    assert_eq!(p.id, "example-broker");
    assert_eq!(p.response_deadline_days, 30);
    assert!(matches!(p.methods[1], Method::WebForm { .. }));
}

#[test]
fn unknown_field_rejected_naming_field() {
    let e = err(&format!("{GOOD}surprise: 1\n"));
    assert!(e.contains("surprise"), "{e}");
}

#[test]
fn missing_legal_basis_rejected() {
    let e = err(&GOOD.replace("legal_basis: gdpr_art_17\n", ""));
    assert!(e.contains("legal_basis"), "{e}");
}

#[test]
fn http_web_form_url_rejected() {
    let e = err(&GOOD.replace("https://privacy", "http://privacy"));
    assert!(e.contains("https"), "{e}");
}

#[test]
fn missing_provenance_rejected() {
    let cut = GOOD.split("provenance:").next().unwrap();
    let e = err(cut);
    assert!(e.contains("provenance"), "{e}");
}

#[test]
fn blank_licence_rejected() {
    let e = err(&GOOD.replace("licence_spdx: CC0-1.0", "licence_spdx: \"\""));
    assert!(e.contains("provenance"), "{e}");
}

#[test]
fn load_dir_reports_file_and_error() {
    let dir = tempfile_dir();
    std::fs::write(dir.join("good.yaml"), GOOD).unwrap();
    std::fs::write(dir.join("bad.yaml"), "id: x\n").unwrap();
    let e = Catalog::load_dir(&dir).unwrap_err();
    assert!(matches!(e, CatalogError::InFile { .. }));
    assert!(e.to_string().contains("bad.yaml"), "{e}");
}

#[test]
fn by_jurisdiction_filters_it_and_us_ca() {
    let dir = tempfile_dir();
    std::fs::write(dir.join("a.yaml"), GOOD).unwrap();
    std::fs::write(
        dir.join("b.yaml"),
        GOOD.replace("example-broker", "us-broker")
            .replace("[EU, IT]", "[US-CA]")
            .replace("gdpr_art_17", "ccpa_delete"),
    )
    .unwrap();
    let c = Catalog::load_dir(&dir).unwrap();
    assert_eq!(c.by_jurisdiction("it").len(), 1);
    assert_eq!(c.by_jurisdiction("US-CA")[0].id, "us-broker");
    assert!(c.by_jurisdiction("FR").is_empty());
}

#[test]
fn repo_playbooks_dir_loads() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../playbooks");
    assert!(!Catalog::load_dir(&dir).unwrap().playbooks.is_empty());
}

fn tempfile_dir() -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!(
        "oblivaroo-cat-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn unknown_field_inside_method_rejected() {
    let e = err(&GOOD.replace(
        "address: privacy@example.com",
        "address: privacy@example.com\n    fax: 1",
    ));
    assert!(e.contains("fax"), "{e}");
}
