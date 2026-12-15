//! Encrypted vault: SQLCipher database whose key is derived with Argon2id from a
//! passphrase and a per-vault random salt stored next to the file (`<path>.salt`).
//! Unlock is manual: no key is ever written to disk.

use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use argon2::Argon2;
use oblivaroo_domain::{Redacted, Subject, SubjectId, Tenant, TenantId};
use rand::Rng;
use rusqlite::{params, Connection, ErrorCode};
use secrecy::{ExposeSecret, SecretString};

const SQLITE_MAGIC: &[u8; 16] = b"SQLite format 3\0";
const SALT_LEN: usize = 16;

#[derive(Debug)]
pub enum VaultError {
    BadKey,
    NotEncrypted,
    Duplicate,
    Io(std::io::Error),
    Db(rusqlite::Error),
}

impl fmt::Display for VaultError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VaultError::BadKey => f.write_str("wrong passphrase or corrupted vault"),
            VaultError::NotEncrypted => f.write_str("file is a plain SQLite database, not a vault"),
            VaultError::Duplicate => f.write_str("name already exists"),
            VaultError::Io(e) => write!(f, "io error: {e}"),
            VaultError::Db(e) => write!(f, "database error: {e}"),
        }
    }
}

impl std::error::Error for VaultError {}

impl From<std::io::Error> for VaultError {
    fn from(e: std::io::Error) -> Self {
        VaultError::Io(e)
    }
}

impl From<rusqlite::Error> for VaultError {
    fn from(e: rusqlite::Error) -> Self {
        match &e {
            rusqlite::Error::SqliteFailure(f, _) if f.code == ErrorCode::ConstraintViolation => {
                VaultError::Duplicate
            }
            _ => VaultError::Db(e),
        }
    }
}

pub struct Vault {
    conn: Connection,
}

fn salt_path(path: &Path) -> PathBuf {
    let mut s = path.as_os_str().to_owned();
    s.push(".salt");
    PathBuf::from(s)
}

fn derive_key_hex(passphrase: &SecretString, salt: &[u8]) -> Result<String, VaultError> {
    let mut key = [0u8; 32];
    Argon2::default()
        .hash_password_into(passphrase.expose_secret().as_bytes(), salt, &mut key)
        .map_err(|_| VaultError::BadKey)?;
    // shortcut: key and hex copies are not zeroized, upgrade with the `zeroize` crate in the hardening milestone (v0.8)
    let hex: String = key.iter().map(|b| format!("{b:02x}")).collect();
    Ok(hex)
}

fn keyed_connection(path: &Path, key_hex: &str) -> Result<Connection, VaultError> {
    let conn = Connection::open(path)?;
    conn.pragma_update(None, "key", format!("x'{key_hex}'"))?;
    // The first read fails if the key is wrong.
    conn.query_row("SELECT count(*) FROM sqlite_master", [], |r| {
        r.get::<_, i64>(0)
    })
    .map_err(|_| VaultError::BadKey)?;
    Ok(conn)
}

impl Vault {
    pub fn create(path: &Path, passphrase: &SecretString) -> Result<Vault, VaultError> {
        let mut salt = [0u8; SALT_LEN];
        rand::rng().fill(&mut salt);
        // create_new: never overwrite an existing vault or salt.
        OpenOptions::new().write(true).create_new(true).open(path)?;
        let written = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(salt_path(path))
            .and_then(|mut f| f.write_all(&salt));
        if let Err(e) = written {
            let _ = fs::remove_file(path);
            return Err(e.into());
        }
        // SQLCipher treats an empty file as a new database and encrypts it on first write.
        let key = derive_key_hex(passphrase, &salt)?;
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "key", format!("x'{key}'"))?;
        conn.execute_batch(include_str!("../migrations/0001_init.sql"))?;
        Ok(Vault { conn })
    }

    pub fn open(path: &Path, passphrase: &SecretString) -> Result<Vault, VaultError> {
        let mut head = [0u8; 16];
        let n = File::open(path)?.read(&mut head)?;
        if n == 16 && &head == SQLITE_MAGIC {
            return Err(VaultError::NotEncrypted);
        }
        let salt = fs::read(salt_path(path))?;
        let key = derive_key_hex(passphrase, &salt)?;
        Ok(Vault {
            conn: keyed_connection(path, &key)?,
        })
    }

    /// Stores the tenant and returns it with its assigned id.
    pub fn insert_tenant(&self, tenant: &Tenant) -> Result<TenantId, VaultError> {
        self.conn.execute(
            "INSERT INTO tenants (name) VALUES (?1)",
            params![tenant.name],
        )?;
        Ok(TenantId(self.conn.last_insert_rowid() as u64))
    }

    pub fn list_tenants(&self) -> Result<Vec<Tenant>, VaultError> {
        let mut st = self
            .conn
            .prepare("SELECT id, name FROM tenants ORDER BY id")?;
        let rows = st.query_map([], |r| {
            Ok(Tenant {
                id: TenantId(r.get::<_, i64>(0)? as u64),
                name: r.get(1)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn insert_subject(&self, s: &Subject) -> Result<SubjectId, VaultError> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO subjects (tenant_id, full_name) VALUES (?1, ?2)",
            params![s.tenant.0 as i64, s.full_name.0],
        )?;
        let id = tx.last_insert_rowid();
        for e in &s.emails {
            tx.execute(
                "INSERT INTO subject_emails (subject_id, email) VALUES (?1, ?2)",
                params![id, e.0],
            )?;
        }
        tx.commit()?;
        Ok(SubjectId(id as u64))
    }

    pub fn list_subjects(&self, tenant: TenantId) -> Result<Vec<Subject>, VaultError> {
        let mut st = self
            .conn
            .prepare("SELECT id, full_name FROM subjects WHERE tenant_id = ?1 ORDER BY id")?;
        let subjects: Vec<(i64, String)> = st
            .query_map(params![tenant.0 as i64], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<_, _>>()?;
        let mut out = Vec::new();
        for (id, name) in subjects {
            let mut es = self
                .conn
                .prepare("SELECT email FROM subject_emails WHERE subject_id = ?1 ORDER BY rowid")?;
            let emails = es
                .query_map(params![id], |r| Ok(Redacted(r.get::<_, String>(0)?)))?
                .collect::<Result<_, _>>()?;
            out.push(Subject {
                id: SubjectId(id as u64),
                tenant,
                full_name: Redacted(name),
                emails,
            });
        }
        Ok(out)
    }
}
