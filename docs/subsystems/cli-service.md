# cli-service

The single binary: headless subcommands, the loopback HTTP/WebSocket service,
the admin API and preview ownership.

Owner paths: `apps/printkit`, `crates/facade`.

## Responsibilities

- Parse and dispatch every subcommand: `pdf`, `print`, `serve`, `preview`,
  `printers`, `papers`, `raw`, `doctor`, `logs`, `stats`, `config`, `plugin`,
  `origin`, `schema`, `version`.
- Run the loopback service: WebSocket protocol dispatch, multipart batch
  upload, admin routes, pairing code and sessions, preview lifecycle.
- Own the single-instance rule for `serve` and `preview` through `serve.lock`
  in the data directory.
- Build the runtime configuration from CLI overrides, environment, config file
  and database, in that precedence order, and report the winning source.
- Map internal errors to exit codes and to structured JSON on `--json`.

## Boundaries

- No platform choice and no rendering logic: `facade` picks the implementation,
  `engine` orchestrates. Subcommand modules translate arguments and print
  results.
- Never bind anything except loopback. Gate 2 fails `0.0.0.0` in code; the
  origin check is not optional.
- `pdf` must never require a printer. Gate 9 runs it with no printer attached
  and builds the binary the later gates use.
- `logs` and `stats` read local files and the local database directly; they
  must work with the service stopped.

## Source map

| Path | Behaviour |
|---|---|
| `apps/printkit/src/main.rs` | Argument parsing, dispatch, exit codes |
| `apps/printkit/src/cmd/*.rs` | One module per subcommand |
| `apps/printkit/src/cmd/mod.rs` | `event_sink` factory shared by one-shot commands and `serve` |
| `apps/printkit/src/cmd/input.rs` | One `-`/file reader; callers choose `E_SCHEMA` or another code |
| `apps/printkit/src/config.rs` | `AppConfig`, source precedence, `config` subcommand |
| `apps/printkit/src/env.rs` | Every `PRINTKIT_*` name the binary reads; debug-only seconds knobs |
| `apps/printkit/src/time_range.rs` | `YYYY-MM-DD`/RFC 3339 bounds shared by logs, stats and records |
| `apps/printkit/src/service/error.rs` | The one HTTP error envelope; status↔code tables and wire-code parsing |
| `apps/printkit/src/service/mod.rs` | `AppState`, router, wiring of store/engine/trace |
| `apps/printkit/src/service/ws.rs` | Frame handling, dispatch to engine methods, job events |
| `apps/printkit/src/service/admin.rs` | Pairing, sessions, origins, tokens, job control |
| `apps/printkit/src/service/lock.rs` | `ServeLock`, inode guard, admin token, cookie and CSRF helpers |
| `apps/printkit/src/service/plugins.rs` | Plugin admin API, enable/disable, leases, gated sink |
| `apps/printkit/src/service/print_batch.rs` | `POST /print/batch` multipart receive |
| `apps/printkit/src/service/observability.rs` | Trace subscribe/tail, logs export |
| `apps/printkit/src/service/records.rs` | Records HTTP views and CSV |
| `apps/printkit/src/service/exports.rs` | Capability URLs; URL decode once, then the engine's `ExportMode::Read` resolver |
| `apps/printkit/src/error.rs` | CLI `Failure`, exit-code table and JSON error output |
| `apps/printkit/src/service/preview.rs` | `PreviewManager`, window ownership |
| `crates/facade/src/lib.rs` | The only crate that picks `platform-mac` or `platform-win` |

## Invariants

- Two processes never serve the same data directory and port: the lock file
  plus inode check makes the second start fail with `E_ALREADY_RUNNING` and
  print the live port. `preview` forwards to the running instance instead of
  opening a second one.
- Admin routes require a session cookie and a CSRF header; a request that is
  only authenticated is not enough for a state change.
- Batch uploads are capped and streamed to a temporary location; the service
  never buffers an entire multipart body in memory.
- A document-triggered error produces a protocol error envelope with a stable
  code, never a panic or a dropped socket.
- Every HTTP failure uses one envelope (`ok: false`, `error.code`,
  `error.message`, optional `error.detail`) built by `service/error.rs`; gate
  19 rejects a hand-built one. A code emitted by a handler exists in
  `ErrorCode::ALL` (`E_CONFIG` included), so a client can always parse it.
- Environment names live in `env.rs`; gate 20 rejects a `PRINTKIT_*` literal in
  a use site, and `docs/environment.md` lists every variable and its scope.
- A missing or unreadable input file, a failed stdin read and an empty raw
  payload are `E_SCHEMA` (exit 2) in `pdf`, `print`, `raw` and `preview`; exit 3
  is reserved for a failure after a job was accepted.
- The database path comes from `printkit_store::database_path`; read-only
  commands open with `Store::open_existing` and never create or chmod.
- Graceful shutdown stops accepting, drains jobs, closes previews and releases
  the lock. `SIGTERM` and `SIGINT` both take that path.

## Verification

```sh
cargo test --workspace --all-features
bash scripts/gates.sh          # 9, 9b, 9c, 9d, 11, 15, 17, 19
bash tests/scripts/pairing_e2e.sh
bash tests/scripts/ws_handshake_limits.sh
bash tests/scripts/ws_idle_limits.sh
bash tests/scripts/signal_shutdown.sh
```

The CLI is documented for users in `docs/cli.md`; this page describes the
internals. When a subcommand's behaviour changes, update both pages.

## Change log

- 2026-11-30: input read failures unified at `E_SCHEMA`; the four commands use
  `cmd/input.rs` and the database path helper.
- 2026-11-30: one `event_sink` factory replaced the CLI and service sink
  construction; the service still creates a real JSONL sink while
  observability is off so enabling it later starts writing.
- 2026-11-30: export reads call the engine resolver in `Read` mode; the
  service keeps only the single percent-decode at the HTTP boundary.
- 2026-11-30: `time_range.rs` replaced the three date-bound parsers; date-only
  bounds stay UTC midnight and an upper bound still includes the whole day.
- 2026-11-30: added `env.rs` as the one environment registry; the four
  debug-only knobs and the platform home variables now use it.
- 2026-11-30: `service/error.rs` became the only HTTP error envelope; the
  nine per-module builders and three status→code tables were deleted. The CLI
  exit-code table and `ErrorCode::from_wire` replaced the local copies.
- 2026-11-30: a second `serve` racing the first database migration now reads
  no DB settings and fails with `E_ALREADY_RUNNING`; the loser never reports
  `E_CONFIG` for a table the winner is still creating.
- 2026-11-25: page created. Configuration precedence and the lock/inode rule
  recorded from `config.rs` and `service/lock.rs`.
