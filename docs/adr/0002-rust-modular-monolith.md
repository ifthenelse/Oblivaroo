# 0002. Rust modular monolith with SQLite/SQLCipher

Status: proposed

## Context
Target is a Raspberry Pi 4B in a container (core <= 64 MB RAM), multi-tenant, with web, TUI, CLI and MCP surfaces sharing one core.

## Decision
One Rust workspace producing one binary; modules as crates behind explicit interfaces; SQLite with SQLCipher as the only datastore; browser and LLM workers are optional external processes. No Redis, PostgreSQL or Node runtime in the core.

## Consequences
Simple deployment and low footprint. Scaling beyond one node is out of scope. Plugin isolation relies on WASM and external workers, not on process-per-module.
