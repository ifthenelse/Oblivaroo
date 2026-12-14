# Oblivaroo v0.1 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A Rust workspace with a domain core, encrypted vault, broker catalogue loader and a CLI that can create a tenant, add a subject, import/validate playbooks and list brokers.

**Architecture:** Modular monolith (ADR 0002). Crates: `oblivaroo-domain` (pure types and state machine, no I/O), `oblivaroo-vault` (SQLCipher + key handling), `oblivaroo-catalog` (playbook schema, loader, provenance), `oblivaroo-cli` (clap binary `oblivaroo`). Dependencies point inward to `domain`.

**Tech Stack:** Rust stable, rusqlite (bundled-sqlcipher), argon2, serde + serde_yaml, clap, thiserror, tempfile (dev).

**Spec:** `docs/specifications/oblivaroo-product-spec.md`

## Global Constraints

- License MIT; every crate `license = "MIT"`, `edition = "2021"`.
- `scripts/verify` must pass: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
- No network access in v0.1; no telemetry.
- Vault unlock is manual: no key on disk by default.
- Identity data is never logged; types holding it implement `Debug` with redaction.
- Four request states stay distinct: `Sent`, `Received`, `DeclaredDeleted`, `Verified`.
- Conventional Commits; one PR per task (stack them, see CONTRIBUTING.md).

## Review Focus

- Wrong passphrase on an existing vault: error `VaultError::BadKey`, file untouched, no partial open.
- Opening a plain (unencrypted) SQLite file as a vault: refused with `VaultError::NotEncrypted`.
- Playbook YAML with unknown fields, missing legal basis or non-HTTPS domains: rejected with the field named.
- Playbook with a `jurisdiction` the dataset licence does not allow redistributing: rejected unless provenance present.
- Illegal state transition (e.g. `Drafted` -> `Verified`): returns `TransitionError`, state unchanged.
- Empty or whitespace-only tenant/subject names; duplicate tenant names (case-insensitive).
- `Debug`/log output of a `Subject` must not contain the email or name.

---

### Task 1: Workspace scaffold

**Files:**
- Create: `Cargo.toml`, `crates/{domain,vault,catalog,cli}/Cargo.toml`, each `src/lib.rs` (cli: `src/main.rs`), `deny.toml`, `rust-toolchain.toml`
- Modify: `.github/workflows/ci.yml` (nothing expected; `rust` job activates when `Cargo.toml` exists)

**Interfaces:**
- Produces: workspace members named `oblivaroo-domain`, `oblivaroo-vault`, `oblivaroo-catalog`, `oblivaroo-cli`; `oblivaroo --version` prints `oblivaroo 0.1.0`.

- [ ] **Step 1: Write failing test** `crates/cli/tests/version.rs`: runs the binary with `--version`, asserts stdout `oblivaroo 0.1.0`.
- [ ] **Step 2: Run** `cargo test -p oblivaroo-cli` → FAIL (no crate).
- [ ] **Step 3: Create** the workspace, `[workspace.dependencies]` pinning shared versions, `deny.toml` allowing MIT/Apache-2.0/BSD/ISC/Unicode licences and denying GPL/AGPL; cli uses clap derive with `version`.
- [ ] **Step 4: Run** `scripts/verify` and `cargo deny check` → PASS.
- [ ] **Step 5: Commit** `feat: add cargo workspace scaffold`

### Task 2: Domain types and request state machine

**Files:** Create `crates/domain/src/{lib,tenant,subject,request}.rs`; Test: `crates/domain/tests/request_state.rs`, `tenant.rs`

**Interfaces:**
- Produces: `enum Role { Owner, Admin, Operator, Viewer }`; `struct Tenant { id: TenantId, name: String }` with `Tenant::new(name: &str) -> Result<Tenant, DomainError>`; `struct Subject { id: SubjectId, tenant: TenantId, full_name: Redacted<String>, emails: Vec<Redacted<String>> }`; `enum RequestState { Drafted, Approved, Sent, Received, Answered, DeclaredDeleted, Verified, Rejected, Expired }`; `RequestState::transition(self, to: RequestState) -> Result<RequestState, TransitionError>`; `struct Redacted<T>(T)` whose `Debug` prints `[redacted]`.

- [ ] **Step 1: Tests**: `drafted_to_verified_is_rejected` (assert `Err(TransitionError{..})`), `approved_must_precede_sent`, `sent_to_received_to_answered_to_declared_deleted_to_verified_is_valid`, `tenant_name_rejects_blank_and_trims`, `subject_debug_has_no_pii` (format `{:?}`, assert no email/name substring).
- [ ] **Step 2: Run** `cargo test -p oblivaroo-domain` → FAIL.
- [ ] **Step 3: Implement** the signatures above; transitions as a `match` table, no I/O.
- [ ] **Step 4: Run** → PASS. **Step 5: Commit** `feat(domain): tenant, subject and request state machine`

### Task 3: Encrypted vault

**Files:** Create `crates/vault/src/{lib,error,kdf}.rs`, `migrations/0001_init.sql`; Test: `crates/vault/tests/vault.rs`

**Interfaces:**
- Consumes: domain types from Task 2.
- Produces: `Vault::create(path: &Path, passphrase: &SecretString) -> Result<Vault, VaultError>`; `Vault::open(path, passphrase) -> Result<Vault, VaultError>`; `Vault::insert_tenant(&self, &Tenant)`, `Vault::list_tenants(&self) -> Result<Vec<Tenant>, VaultError>`, `insert_subject`, `list_subjects(&self, TenantId)`; `enum VaultError { BadKey, NotEncrypted, Io(..), Db(..) }`.

- [ ] **Step 1: Tests**: `roundtrip_tenant_after_reopen`, `wrong_passphrase_is_bad_key_and_file_unchanged` (compare file hash before/after), `plain_sqlite_file_is_not_encrypted`, `duplicate_tenant_name_case_insensitive_fails`, `raw_file_does_not_contain_subject_name` (read bytes, assert absent).
- [ ] **Step 2: Run** `cargo test -p oblivaroo-vault` → FAIL.
- [ ] **Step 3: Implement**: Argon2id derives the SQLCipher key from passphrase and a per-vault random salt stored in a sidecar header file `<path>.salt`; schema via embedded migrations; `PRAGMA key` as raw key, verify with a `SELECT count(*) FROM sqlite_master`.
- [ ] **Step 4: Run** → PASS. **Step 5: Commit** `feat(vault): sqlcipher vault with argon2id key derivation`

### Task 4: Catalogue playbooks and provenance

**Files:** Create `crates/catalog/src/{lib,playbook,provenance}.rs`, `schemas/playbook.schema.json`, `playbooks/example-broker.yaml`, `docs/datasets.md`; Test: `crates/catalog/tests/playbook.rs`

**Interfaces:**
- Produces: `struct Playbook { id, name, jurisdictions: Vec<String>, methods: Vec<Method>, legal_basis: LegalBasis, response_deadline_days: u16, provenance: Provenance }`; `enum Method { Email { address }, WebForm { url }, Pec { address } }`; `Playbook::from_yaml(&str) -> Result<Playbook, CatalogError>` (serde `deny_unknown_fields`); `Catalog::load_dir(&Path) -> Result<Catalog, CatalogError>`; `Catalog::by_jurisdiction(&self, &str) -> Vec<&Playbook>`.

- [ ] **Step 1: Tests**: `example_broker_parses`, `unknown_field_rejected_naming_field`, `missing_legal_basis_rejected`, `http_web_form_url_rejected`, `missing_provenance_rejected`, `load_dir_reports_file_and_error`, `by_jurisdiction_filters_it_and_us_ca`.
- [ ] **Step 2: Run** `cargo test -p oblivaroo-catalog` → FAIL.
- [ ] **Step 3: Implement** per signatures; `Provenance { source_url, licence_spdx, retrieved_on }` is mandatory; `docs/datasets.md` lists sources and licences (Delistd MIT; OpenOptOut AGPL reference only, nothing imported).
- [ ] **Step 4: Run** → PASS. **Step 5: Commit** `feat(catalog): playbook schema, loader and provenance`

### Task 5: CLI

**Files:** Modify `crates/cli/src/main.rs`; Create `crates/cli/src/commands/{vault,tenant,subject,brokers}.rs`; Test: `crates/cli/tests/cli.rs`

**Interfaces:**
- Consumes: `Vault`, `Catalog`, domain types.
- Produces commands: `oblivaroo vault init <path>`, `oblivaroo tenant add <name>`, `oblivaroo subject add --tenant <name> --name <n> --email <e>`, `oblivaroo brokers list [--jurisdiction IT]`, `oblivaroo catalog validate <dir>`; passphrase read from `OBLIVAROO_PASSPHRASE` or an interactive no-echo prompt; exit code 0 ok, 2 invalid input, 3 bad key.

- [ ] **Step 1: Tests** with `assert_cmd`: `init_add_list_roundtrip`, `wrong_passphrase_exits_3`, `validate_reports_bad_playbook_exit_2`, `brokers_list_jurisdiction_filter`, `subject_add_output_has_no_email`.
- [ ] **Step 2: Run** `cargo test -p oblivaroo-cli` → FAIL. **Step 3: Implement.** **Step 4: Run** → PASS. **Step 5: Commit** `feat(cli): vault, tenant, subject and catalogue commands`

### Task 6: Footprint guard in CI

**Files:** Create `.github/workflows/bench.yml`, `benchmarks/rss.sh`

**Interfaces:** `benchmarks/rss.sh <binary>` prints peak RSS in MB after `vault init` + `brokers list`; exits 1 if above 64.

- [ ] **Step 1: Write** the script and a test case that runs it on a deliberately tiny stub (`/bin/true`) expecting exit 0. **Step 2: Run** locally → PASS. **Step 3: Workflow** runs on `main` and tags only (not PRs), on `ubuntu-24.04-arm` and `ubuntu-latest`, with `concurrency: { group: bench-${{ github.ref }}, cancel-in-progress: false }`. **Step 4: Commit** `ci: add peak RSS guard`

---

## Self-review

Spec coverage: tenancy/roles (T2), identity redaction (T2), vault manual unlock (T3), dataset provenance and licences (T4), CLI (T5), footprint budget (T6). Not in v0.1 by design: email, scheduler, GUI, TUI, MCP, plugins, PEC (v0.2+). Open decision for execution: stack of 6 PRs, one per task, base branch = previous task.
