use std::io::{BufRead, IsTerminal};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use oblivaroo_catalog::Catalog;
use oblivaroo_domain::{Redacted, Subject, SubjectId, Tenant, TenantId};
use oblivaroo_vault::{Vault, VaultError};
use secrecy::SecretString;

const EXIT_INVALID: u8 = 2;
const EXIT_BAD_KEY: u8 = 3;

/// Self-hosted engine for exercising privacy rights against data brokers.
#[derive(Parser)]
#[command(name = "oblivaroo", version)]
struct Cli {
    /// Path of the vault file.
    #[arg(
        long,
        global = true,
        env = "OBLIVAROO_VAULT",
        default_value = "oblivaroo.vault"
    )]
    vault: PathBuf,
    /// Read the vault passphrase from the first line of stdin instead of OBLIVAROO_PASSPHRASE.
    #[arg(long, global = true)]
    passphrase_stdin: bool,
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Create a new encrypted vault.
    VaultInit,
    Tenant {
        #[command(subcommand)]
        cmd: TenantCmd,
    },
    Subject {
        #[command(subcommand)]
        cmd: SubjectCmd,
    },
    Brokers {
        #[command(subcommand)]
        cmd: BrokersCmd,
    },
    Catalog {
        #[command(subcommand)]
        cmd: CatalogCmd,
    },
}

#[derive(Subcommand)]
enum TenantCmd {
    Add { name: String },
}

#[derive(Subcommand)]
enum SubjectCmd {
    Add {
        #[arg(long)]
        tenant: String,
        #[arg(long)]
        name: String,
        #[arg(long)]
        email: Vec<String>,
    },
}

#[derive(Subcommand)]
enum BrokersCmd {
    List {
        #[arg(long)]
        jurisdiction: Option<String>,
        #[arg(long, env = "OBLIVAROO_CATALOG", default_value = "playbooks")]
        catalog: PathBuf,
    },
}

#[derive(Subcommand)]
enum CatalogCmd {
    Validate { dir: PathBuf },
}

struct Failure(u8, String);

impl From<VaultError> for Failure {
    fn from(e: VaultError) -> Self {
        let code = if matches!(e, VaultError::BadKey) {
            EXIT_BAD_KEY
        } else {
            EXIT_INVALID
        };
        Failure(code, e.to_string())
    }
}

fn invalid(msg: impl Into<String>) -> Failure {
    Failure(EXIT_INVALID, msg.into())
}

fn passphrase(from_stdin: bool) -> Result<SecretString, Failure> {
    let raw = if from_stdin {
        let mut line = String::new();
        std::io::stdin()
            .lock()
            .read_line(&mut line)
            .map_err(|e| invalid(e.to_string()))?;
        line.trim_end_matches(['\r', '\n']).to_owned()
    } else {
        match std::env::var("OBLIVAROO_PASSPHRASE") {
            Ok(v) => v,
            // Interactive terminal: prompt without echo.
            Err(_) if std::io::stdin().is_terminal() => {
                rpassword::prompt_password("Vault passphrase: ")
                    .map_err(|e| invalid(e.to_string()))?
            }
            Err(_) => {
                return Err(invalid(
                    "set OBLIVAROO_PASSPHRASE or pass --passphrase-stdin",
                ))
            }
        }
    };
    if raw.is_empty() {
        return Err(invalid("passphrase must not be empty"));
    }
    Ok(SecretString::from(raw))
}

fn find_tenant(vault: &Vault, name: &str) -> Result<TenantId, Failure> {
    vault
        .list_tenants()?
        .into_iter()
        .find(|t| t.name.eq_ignore_ascii_case(name.trim()))
        .map(|t| t.id)
        .ok_or_else(|| invalid(format!("no such tenant: {name}")))
}

fn run(cli: Cli) -> Result<(), Failure> {
    match cli.command {
        Cmd::Catalog {
            cmd: CatalogCmd::Validate { dir },
        } => {
            let c = Catalog::load_dir(&dir).map_err(|e| invalid(e.to_string()))?;
            println!("{} playbooks valid", c.playbooks.len());
        }
        Cmd::Brokers {
            cmd:
                BrokersCmd::List {
                    jurisdiction,
                    catalog,
                },
        } => {
            let c = Catalog::load_dir(&catalog).map_err(|e| invalid(e.to_string()))?;
            let list: Vec<_> = match &jurisdiction {
                Some(j) => c.by_jurisdiction(j),
                None => c.playbooks.iter().collect(),
            };
            for p in list {
                println!("{}\t{}\t{}", p.id, p.name, p.jurisdictions.join(","));
            }
        }
        Cmd::VaultInit => {
            Vault::create(&cli.vault, &passphrase(cli.passphrase_stdin)?)?;
            println!("vault created at {}", cli.vault.display());
        }
        Cmd::Tenant {
            cmd: TenantCmd::Add { name },
        } => {
            let vault = Vault::open(&cli.vault, &passphrase(cli.passphrase_stdin)?)?;
            let tenant = Tenant::new(&name).map_err(|e| invalid(e.to_string()))?;
            let id = vault.insert_tenant(&tenant)?;
            println!("tenant {} added ({})", tenant.name, id.0);
        }
        Cmd::Subject {
            cmd:
                SubjectCmd::Add {
                    tenant,
                    name,
                    email,
                },
        } => {
            if name.trim().is_empty() {
                return Err(invalid("subject name must not be blank"));
            }
            let vault = Vault::open(&cli.vault, &passphrase(cli.passphrase_stdin)?)?;
            let tenant_id = find_tenant(&vault, &tenant)?;
            let id = vault.insert_subject(&Subject {
                id: SubjectId(0),
                tenant: tenant_id,
                full_name: Redacted(name.trim().to_owned()),
                emails: email.into_iter().map(Redacted).collect(),
            })?;
            // Never echo identity data.
            println!("subject {} added to tenant {}", id.0, tenant.trim());
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(Failure(code, msg)) => {
            eprintln!("error: {msg}");
            ExitCode::from(code)
        }
    }
}
