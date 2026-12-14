# Oblivaroo product spec (v0 to v1.0)

Source: design chat plus owner decisions of 2026-12-13/14. License MIT. Language Rust. Name: Oblivaroo (binary `oblivaroo`).

## Decisions
| Topic | Decision |
| --- | --- |
| Audience | Open source, self-hosted by individuals and companies |
| Tenancy | Multi-tenant; roles owner, admin, operator, viewer; a tenant has several monitored subjects |
| Markets | EU/Italy (GDPR, PEC) and US (CCPA) |
| Identity data | Sent only where exposure is evidenced or after explicit confirmation; never broadcast |
| Sending | Every send needs user approval; batch approval is opt-in per trusted broker |
| Email | SMTP/IMAP with auto-discovery and a built-in provider DB; app passwords in v0.2, OAuth2 later; HTTP/SOCKS5 proxy global with per-tenant override |
| Setup | Wizard in web GUI, TUI (also via SSH, always TUI), CLI and MCP, with provider auto-discovery and user confirmation |
| Browser forms | Separate optional container, from v0.6; v0.1-v0.5 are email/PEC only |
| Vault | Manual unlock by default; optional auto-unlock with an external key |
| Datasets | Start from existing datasets with compatible licenses (Delistd is MIT); AGPL sources (OpenOptOut) are functional reference only; every source tracked in `docs/datasets.md` |
| i18n | English source; en, it, fr, de, es, zh, ja, ar from v0.3 (RTL for ar) |
| Release | Multi-arch (amd64, arm64) OCI images on GHCR; binaries signed with cosign |

## Architecture
Modular monolith, one binary, SQLite + SQLCipher, Axum + HTMX/Askama, Ratatui, rmcp, Wasmi plugins, lettre + async-imap. Request lifecycle is a persistent state machine: drafted, approved, sent, received, answered, verified, with deadlines and chasers. Four distinct states are never merged: sent, received, broker-declared deleted, publicly verified. Details: `docs/architecture.md`.

## Roadmap
v0.1 catalogue, CLI, vault. v0.2 SMTP/IMAP requests, scheduler. v0.3 web GUI, auth, MFA, passkeys, i18n. v0.4 TUI, SSH, tunnels, PEC. v0.5 plugin SDK, WASM, registry. v0.6 MCP, LLM, browser worker. v0.7 exposure search, verification. v0.8 backup, DR, hardening. v0.9 ARM64 benchmarks, audit, signing. v1.0 stable.

## Budgets (targets, not measured)
Core idle <= 20 MB, working <= 64 MB, container limit 128 MB, binary <= 35 MB, image <= 80 MB, start <= 2 s.

## Open questions
Licensing of each imported dataset; PEC provider quirks; legal review of templates per jurisdiction.
