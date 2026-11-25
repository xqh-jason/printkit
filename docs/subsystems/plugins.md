# plugins

The plugin contract and host: built-in and manifest-only plugins, their
capabilities, hooks, configuration and UI contributions.

Owner paths: `crates/plugin-api`, `crates/plugin-host`, `plugins/observability`,
`plugins/records`.

## Responsibilities

- `plugin-api` defines the stable contract: `PLUGIN_API = 1`, `Manifest`
  (`Builtin` or `External`), permissions (`FileAccess`, `BridgePermissions`),
  capabilities, config schema, hook contract, service traits (`RecordStore`,
  `UsageSink`) and UI slots.
- `plugin-host` owns the registry file `plugins.toml`: load, migrate a core-only
  file, save under a file lock, keep backups, and resolve plugin state.
- `plugin-host` runs hooks on a bounded worker pool with a timeout; a slow hook
  is dropped and reported, never awaited by the print path.
- Built-ins: `observability` (trace methods, log export) and `records`
  (read-only record queries plus the usage writer).
- The service exposes admin endpoints and a lease so the desktop UI knows which
  plugin owns a page; the lease TTL is 60 seconds by default and can be raised
  per environment for tests.

## Boundaries

- A plugin crate may depend only on `printkit-plugin-api`; it may not reach
  `core`, `engine`, `store` or another plugin. Gate 6c enforces this edge.
- Enabled plugins never widen the print path's failure domain: plugin failure
  is fail-open, and core printing works with every plugin disabled.
- No plugin may add a network destination. Capabilities are declared, and the
  print path itself only performs user-requested URL fetches.

## Source map

| Path | Behaviour |
|---|---|
| `crates/plugin-api/src/manifest.rs` | `Manifest`, `Kind`, `Requires`, `Provides`, permissions |
| `crates/plugin-api/src/api.rs` | `ApiVersion`, `ApiError` |
| `crates/plugin-api/src/hook.rs` | `HookPhase`, `HookCtx`, `HookOutcome`, `JobHook`, timeout |
| `crates/plugin-api/src/config.rs` | Config property kinds and `validate_config` |
| `crates/plugin-api/src/ui.rs` | `UiSlot`, `UiContribution` validation |
| `crates/plugin-api/src/service.rs` | `RecordStore`, `UsageSink` traits |
| `crates/plugin-host/src/file.rs` | `plugins.toml` load/save, lock, backups, `migrate_core` |
| `crates/plugin-host/src/registry.rs` | Registry and state resolution |
| `crates/plugin-host/src/hook.rs` | `HookRunner`, worker count, timeouts |
| `crates/plugin-host/src/builtins.rs` | The built-in catalogue |
| `plugins/observability/src/lib.rs` | Trace and log-export plugin |
| `plugins/records/src/lib.rs` | Records plugin |
| `apps/printkit/src/service/plugins.rs` | Admin API, enable/disable, lease, gated sink |

## Invariants

- A plugin that fails to load, or whose config does not validate, is disabled
  with a reason; it never stops the service from starting.
- The registry file is written atomically under a lock; a crash mid-write
  leaves the previous file plus a backup, never a truncated one.
- Hook execution is bounded and isolated: a hook cannot delay a print past its
  timeout, and a panic in a hook does not unwind the print path.
- Disabling a plugin removes its pages and methods; a stale UI lease expires
  instead of pinning a page forever.
- The API version is checked before any capability is used; an unknown major
  version is rejected, not partially honoured.

## Verification

```sh
cargo test -p printkit-plugin-api -p printkit-plugin-host --all-features
bash tests/scripts/plugins_e2e.sh
bash tests/scripts/plugins_core_only_e2e.sh
bash tests/scripts/plugins_concurrency.sh
bash tests/scripts/plugins_jsonl_retention.sh
bash tests/scripts/plugins_fail_open_e2e.sh
bash tests/scripts/template_e2e.sh
bash tests/scripts/s2_absence_e2e.sh
```

Gate 17 is the aggregate: admin API, gates, lease TTL, core-only printing,
concurrency and retention. `plugins_core_only_e2e.sh` is the load-bearing one:
it proves the product still prints with every plugin off.

## Change log

- 2026-11-25: page created. The fail-open and core-only invariants were already
  encoded in gate 17; this page states them where a plugin author will read
  them.
