# Daemon footprint: runtime and libraries (issue #21, part of #15)

Question: with which async runtime and libraries (lettre, async-imap or sync imap, an in-process scheduler) can the email-sending/receiving daemon stay within 64 MB peak RSS (idle <= 20 MB) on a Raspberry Pi 4B (ARM64)? Budgets come from `intent.md` and the product spec (idle <= 20 MB, working <= 64 MB, container limit 128 MB, binary <= 35 MB).

## Verdict

**Yes, with a wide margin.** Every combination measured stays below ~13 MB peak RSS, about 5x under the 64 MB working budget, and the idle footprint sits at ~9 MB, under half of the 20 MB idle budget. The runtime choice moves RSS by under 1 MB. The budget is decided by working-set data (message bodies, attachments, SQLCipher page cache, concurrent connections), not by the runtime or library choice.

Recommendation:
1. Use **tokio, current-thread runtime** (or multi-thread with `worker_threads(2)`) for the daemon. A single-threaded runtime is enough for a tool that sends and polls mail for a few accounts, and it avoids per-thread stacks and allocator arenas.
2. Use **lettre** (async, tokio1 + rustls) and **async-imap** (runtime-tokio). The sync `imap` crate is equally cheap in memory, but a sync design needs one OS thread per IMAP connection and does not fit the Axum web surface already planned in ADR 0002.
3. Use an **in-process scheduler built on `tokio::time`** (interval/sleep_until over rows in the SQLCipher state machine). No scheduler crate is needed; deadlines and chasers are persisted in the DB, so the in-memory part is just one timer.
4. Keep SQLCipher access on a small number of connections, and set `PRAGMA cache_size` explicitly (see below).

## Measurements

Method. A throwaway crate, kept outside the repo and not committed, linked the candidate libraries and ran each scenario in a separate process. RSS and HWM (peak RSS) come from `/proc/self/status` (`VmRSS`, `VmHWM`). Release profile: `opt-level="s"`, LTO, `codegen-units=1`, `panic="abort"`, `strip`. Versions: tokio 1.54.2, lettre 0.11.26 (`tokio1-rustls`, `ring`), async-imap 0.11.3, imap 3.0.0-alpha.15, rusqlite 0.37 with `bundled-sqlcipher-vendored-openssl`.

Workload per scenario, in order: open an encrypted SQLCipher DB, insert 20,000 rows in one transaction, build the runtime, run five 50 ms timer ticks (the scheduler stand-in), send one message with a 1 MB attachment through lettre to a loopback SMTP server, then log in, SELECT and FETCH a 200 KB message through a loopback IMAP server.

| Scenario | after SQLCipher + 20k rows | runtime built | after SMTP send | after IMAP fetch | peak (HWM) | threads (peak) |
| --- | --- | --- | --- | --- | --- | --- |
| tokio current-thread | 8.1 MB | 8.3 MB | 8.5 MB | 8.8 MB | 12.3 MB | 1 |
| tokio multi-thread, 2 workers | 8.3 MB | 8.7 MB | 8.9 MB | 9.2 MB | 12.7 MB | 3 |
| tokio multi-thread, default (4 cores here) | 8.2 MB | 8.7 MB | 9.1 MB | 9.3 MB | 12.9 MB | 5 |
| sync threads (lettre sync + `imap` crate) | 8.1 MB | n/a | 8.4 MB | 8.7 MB | 12.1 MB | 2 |

Baseline process RSS before any work is 3.9 MB; opening SQLCipher adds ~3.7 MB; the stripped release binary containing both the sync and async stacks plus vendored OpenSSL is 7.0 MB.

Reading the numbers:
- The peak (HWM ~12 MB) is the 1 MB attachment: lettre builds the message, base64-encodes it and the transport buffers it, so peak is a few times the attachment size. It falls back after the send. Large attachments (ID scans) are the real driver of working RSS.
- Multi-thread vs current-thread differs by ~0.4-0.9 MB at idle. Each tokio worker thread reserves a 2 MiB virtual stack by default ([tokio `Builder::thread_stack_size`](https://docs.rs/tokio/latest/tokio/runtime/struct.Builder.html#method.thread_stack_size)); that is address space and only touched pages count toward RSS. The default worker count equals the CPU count ([`worker_threads`](https://docs.rs/tokio/latest/tokio/runtime/struct.Builder.html#method.worker_threads)), 4 on the Pi 4B, so the multi-thread cost is bounded.
- Sync threads are not cheaper than async here; they only save the runtime (~0.1-0.4 MB) and cost one thread per concurrent connection.

## Limits of these measurements (be honest)

- **Measured on x86_64, not ARM64.** The sandbox has no ARM64 hardware or emulator. Rust code is generally of similar size on aarch64, and allocator and page-size behaviour is similar (4 KiB pages on Raspberry Pi OS 64-bit), but treat the numbers as indicative. The roadmap already schedules ARM64 CI benchmarks (v0.9); this study should be re-run there, and the harness is small enough to reuse.
- **Loopback plaintext, no TLS.** A real SMTP/IMAP session adds a rustls handshake and buffers. Typical rustls per-connection state is in the tens of KB, but it is not measured here.
- **One account, one connection each.** The multi-tenant case multiplies connections; budget ~0.3-0.5 MB per concurrent mailbox connection as an estimate (not measured), plus message buffers.
- The fake servers are minimal (no MIME parsing on the server side), IMAP IDLE was not exercised.
- Page cache: SQLite defaults to a cache of about 2 MB per connection (`cache_size` -2000 KiB, [SQLite PRAGMA cache_size](https://www.sqlite.org/pragma.html#pragma_cache_size)); with N connections the cache scales linearly, so cap it explicitly. SQLCipher encrypts per page, which adds CPU rather than a large memory overhead ([SQLCipher design](https://www.zetetic.net/sqlcipher/design/)); this was consistent with the +3.7 MB seen at open (mostly OpenSSL init and the library itself).

## Library notes (primary sources)

- **lettre**: async transport behind features `tokio1` and `tokio1-rustls` (or `tokio1-native-tls`); also has an optional connection `pool` feature, off by default, which should stay off to avoid idle connections ([lettre Cargo.toml / docs](https://docs.rs/lettre/0.11.26/lettre/)). Using `ring` avoids pulling aws-lc (larger binary); with the default rustls crypto provider the build also pulled `aws-lc-sys`, so pick the provider deliberately.
- **async-imap 0.11**: runtime-agnostic; select `runtime-tokio` ([crate](https://docs.rs/async-imap)). It returns streams, so fetches can be consumed incrementally rather than buffering a whole mailbox.
- **imap 3.0 (alpha)**: sync client by jonhoo, maintained, still an alpha release line ([repo](https://github.com/jonhoo/rust-imap)); a pre-release dependency is a maintenance risk the async option does not carry.
- **tokio**: `current_thread` and `multi_thread` flavours, `worker_threads`, `thread_stack_size`, `max_blocking_threads` are all configurable ([Builder docs](https://docs.rs/tokio/latest/tokio/runtime/struct.Builder.html)). Note `spawn_blocking` (used by rusqlite wrappers) can create up to 512 blocking threads by default; cap with `max_blocking_threads`.
- **Scheduler**: `tokio::time::interval` / `sleep_until` is sufficient. External scheduler crates (cron-style) add dependencies without removing the need to persist deadlines in the DB.

## Practical budget rules for the daemon

1. `tokio::runtime::Builder::new_current_thread()`, or `new_multi_thread().worker_threads(2).max_blocking_threads(4)`.
2. Stream attachments from disk/DB into the message where possible; a 1 MB attachment costs several MB transiently, so process one outgoing message at a time per tenant and bound concurrency with a semaphore.
3. Set `PRAGMA cache_size` (e.g. -2000) and limit SQLCipher connections to a small pool.
4. In glibc builds consider `MALLOC_ARENA_MAX=2` for the multi-thread flavour; musl or jemalloc/mimalloc are alternatives to benchmark on ARM64 (not measured here).
5. Add an ARM64 CI benchmark that records VmRSS idle and VmHWM under a scripted send/receive load, failing at 20 MB / 64 MB.

## Reproduce

The harness is not committed (no dependencies may be added to the repo). It is ~100 lines: a `main.rs` printing `VmRSS`/`VmHWM` after each phase and a Python loopback SMTP/IMAP stub. Dependencies are listed in Method above.
