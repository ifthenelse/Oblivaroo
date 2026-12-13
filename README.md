# Oblivaroo

Self-hosted, local-first engine that exercises your privacy rights (GDPR, CCPA) against data brokers on your behalf. An open source alternative to Incogni and DeleteMe, for individuals, families and organizations.

> **Status:** pre-alpha, in design. Nothing is usable yet. See [docs/](docs/index.md) and the [roadmap](https://github.com/ifthenelse/Oblivaroo/milestones).

## Goals

- Rust, single binary, low footprint (core targets Raspberry Pi 4B in a container, see budget in the roadmap).
- Multi-tenant with roles; one instance can protect several people.
- Markets: EU/Italy (GDPR, PEC) and US (CCPA).
- Interfaces: web GUI, TUI (also over SSH), CLI and MCP, all with a setup wizard and provider auto-discovery for email settings (proxy supported, user confirmation for every send).
- Encrypted database, MFA and passkeys, plugin system (declarative playbooks, WASM), community registry.
- Deterministic core; AI is optional and never touches the vault directly.

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) (includes how to open PRs and stacked PRs) and [SECURITY.md](SECURITY.md).

## License

[MIT](LICENSE). Broker datasets imported from third parties keep their own licenses, tracked in `docs/datasets.md` once added.
