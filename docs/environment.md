# Environment variables

The names a release build reads are defined once in
`apps/printkit/src/env.rs`; gate 20 rejects a `PRINTKIT_*` literal anywhere else
under `apps/printkit/src`. A variable added to the binary goes into that
module, this page and the use site that reads it.

## Runtime configuration

Parsed by `apps/printkit/src/config.rs` with the precedence CLI > environment >
`config.toml` > default. Each value records which source won, so
`printkit config --json` explains it.

| Variable | Purpose |
|---|---|
| `PRINTKIT_DATA_DIR` | Data directory; read before `config.toml` so it decides where the file lives |
| `PRINTKIT_LOG` | Log level: `off`, `debug`, `info`, `usage-only` |
| `PRINTKIT_PORT` | Loopback service port |
| `PRINTKIT_RENDER_WORKERS` | Renderer instance count |
| `PRINTKIT_QUEUE_MAX` | Bounded job queue length |
| `PRINTKIT_QUEUE_TIMEOUT_MS` | Queue wait deadline |
| `PRINTKIT_FETCH_TIMEOUT_MS` | URL fetch timeout |
| `PRINTKIT_FETCH_MAX_BYTES` | Per-URL fetch byte ceiling |

## Debug-only knobs

Honoured only in a debug build; a release build ignores them, so a shipped
script cannot widen the SSRF guard, retention sweep or lease lifetime.

| Variable | Purpose |
|---|---|
| `PRINTKIT_ALLOW_PRIVATE_FETCH` | `1` lets URL items reach loopback/private hosts (URL fixtures) |
| `PRINTKIT_RECORDS_SWEEP_SECS` | Retention sweep interval in seconds |
| `PRINTKIT_PLUGIN_LEASE_TTL_SECS` | Plugin lease TTL in seconds; zero keeps the default |
| `PRINTKIT_WS_IDLE_SECS` | Idle WebSocket timeout in seconds |

## Platform defaults

Read by `config.rs` only when no data directory was configured.

| Variable | Platform | Purpose |
|---|---|---|
| `HOME` | macOS, Unix | Base for `~/Library/Application Support/printkit` or `~/.local/share` |
| `LOCALAPPDATA` | Windows | Base for `%LOCALAPPDATA%\printkit` |
| `XDG_DATA_HOME` | Unix, not macOS | Overrides `~/.local/share` |

## Desktop shell

Read by `apps/desktop/src-tauri` for development and tests; the shipped
business window does not document them as user configuration.

| Variable | Purpose |
|---|---|
| `PRINTKIT_SIDECAR_PATH` | Use an explicit `printkit` sidecar instead of searching beside the shell |
| `PRINTKIT_DESKTOP_REQUIRE_SIDECAR` | Fail the shell instead of starting without a sidecar |
| `PRINTKIT_LAYOUT_FILE` | Alternate persisted window-layout file |
| `PRINTKIT_TEST_DATA`, `PRINTKIT_TEST_PORT` | Test harness data directory and port |

## Test-only seams

| Variable | Crate | Purpose |
|---|---|---|
| `PRINTKIT_TEST_HOOK` | `crates/plugin-host` | `sleep`, `panic` or `warn` selects a hook behaviour in tests |

The acceptance scripts under `tests/scripts/` and `scripts/` also read their
own variables (`PRINTKIT_BIN`, `PRINTKIT_KEEP_DATA`, `PRINTKIT_CUPS_TEST_*`,
`PRINTKIT_BENCH_*`, `PRINTKIT_GUI_E2E`, …). Those are test/CI inputs, not
product configuration; each script names the default it applies.
