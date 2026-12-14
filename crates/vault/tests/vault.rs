use oblivaroo_domain::{Redacted, Subject, SubjectId, Tenant, TenantId};
use oblivaroo_vault::{Vault, VaultError};
use secrecy::SecretString;
use std::fs;

fn pw(s: &str) -> SecretString {
    SecretString::from(s.to_owned())
}

#[test]
fn roundtrip_tenant_after_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("v.db");
    let id = {
        let v = Vault::create(&path, &pw("correct horse")).unwrap();
        v.insert_tenant(&Tenant::new("Family").unwrap()).unwrap()
    };
    let v = Vault::open(&path, &pw("correct horse")).unwrap();
    let ts = v.list_tenants().unwrap();
    assert_eq!(ts.len(), 1);
    assert_eq!((ts[0].id, ts[0].name.as_str()), (id, "Family"));
}

#[test]
fn wrong_passphrase_is_bad_key_and_file_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("v.db");
    Vault::create(&path, &pw("right")).unwrap();
    let before = fs::read(&path).unwrap();
    let err = Vault::open(&path, &pw("wrong")).err().unwrap();
    assert!(matches!(err, VaultError::BadKey), "{err:?}");
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn plain_sqlite_file_is_not_encrypted() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("plain.db");
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute_batch("CREATE TABLE t(x);")
        .unwrap();
    let err = Vault::open(&path, &pw("x")).err().unwrap();
    assert!(matches!(err, VaultError::NotEncrypted), "{err:?}");
}

#[test]
fn duplicate_tenant_name_case_insensitive_fails() {
    let dir = tempfile::tempdir().unwrap();
    let v = Vault::create(&dir.path().join("v.db"), &pw("p")).unwrap();
    v.insert_tenant(&Tenant::new("Family").unwrap()).unwrap();
    let err = v
        .insert_tenant(&Tenant::new("fAMILY").unwrap())
        .unwrap_err();
    assert!(matches!(err, VaultError::Duplicate), "{err:?}");
}

#[test]
fn raw_file_does_not_contain_subject_name() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("v.db");
    let v = Vault::create(&path, &pw("p")).unwrap();
    let t = v.insert_tenant(&Tenant::new("T").unwrap()).unwrap();
    v.insert_subject(&Subject {
        id: SubjectId(0),
        tenant: t,
        full_name: Redacted("Mario Rossi".into()),
        emails: vec![Redacted("mario@example.org".into())],
    })
    .unwrap();
    drop(v);
    let raw = fs::read(&path).unwrap();
    assert!(!raw.windows(5).any(|w| w == b"Mario"));
    let v = Vault::open(&path, &pw("p")).unwrap();
    let subs = v.list_subjects(t).unwrap();
    assert_eq!(subs[0].full_name.0, "Mario Rossi");
    assert_eq!(subs[0].emails[0].0, "mario@example.org");
}

#[test]
fn create_refuses_to_overwrite_existing_vault() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("v.db");
    Vault::create(&path, &pw("p")).unwrap();
    assert!(matches!(
        Vault::create(&path, &pw("p")).err().unwrap(),
        VaultError::Io(_)
    ));
}

#[test]
fn subjects_are_scoped_to_their_tenant() {
    let dir = tempfile::tempdir().unwrap();
    let v = Vault::create(&dir.path().join("v.db"), &pw("p")).unwrap();
    let a = v.insert_tenant(&Tenant::new("A").unwrap()).unwrap();
    assert!(v.list_subjects(a).unwrap().is_empty());
    assert!(v.list_subjects(TenantId(999)).unwrap().is_empty());
}
