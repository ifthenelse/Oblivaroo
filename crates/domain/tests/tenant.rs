use oblivaroo_domain::{DomainError, Redacted, Subject, SubjectId, Tenant, TenantId};

#[test]
fn tenant_name_rejects_blank_and_trims() {
    assert_eq!(Tenant::new("   ").unwrap_err(), DomainError::BlankName);
    assert_eq!(Tenant::new("").unwrap_err(), DomainError::BlankName);
    assert_eq!(Tenant::new("  Family ").unwrap().name, "Family");
}

#[test]
fn subject_debug_has_no_pii() {
    let s = Subject {
        id: SubjectId(1),
        tenant: TenantId(1),
        full_name: Redacted("Mario Rossi".into()),
        emails: vec![Redacted("mario@example.org".into())],
    };
    let out = format!("{s:?}");
    assert!(
        !out.contains("Mario") && !out.contains("example.org"),
        "{out}"
    );
}
