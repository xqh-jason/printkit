# Governance task pool

Ranked by value divided by risk. `Ready` means the call sites and tests are
understood; `Decision` means a product or compatibility call is needed first.
Every task names its evidence; a task without a caller analysis is not ready.

## Done

| ID | Round | Result |
|---|---|---|
| T1 | `6ea0652` | One HTTP error envelope; `E_CONFIG` in `ErrorCode::ALL`; gate 19 |
| T2 | `cb2ccf2` | Gate 5e and SDK/desktop CI checks for generated bindings and size |
| T3 | 2026-11-30 | Removed dead/shallow public API; test-only helpers are `cfg(test)` |
| T4 | 2026-11-30 | PDF header, encryption predicate and depth limit single-sourced |
| T5 | 2026-11-30 | `env.rs` registry; gate 20; `docs/environment.md`; C25 |
| T7 | 2026-11-30 | `time_range.rs`; one UTC date/RFC 3339 bound for logs, stats, records |
| T6 | 2026-11-30 | `ExportMode::{Write,Read}`; service delegates to the engine; ADR 0004 |
| T12 | 2026-11-30 | `event_sink` factory; service keeps only the gate and rotation |
| T14 | 2026-11-30 | Gate 18 resolves owner-relative paths; gates 12/13 cover plugins |
| T8 | 2026-11-30 | Input read failures are `E_SCHEMA` (exit 2) for pdf/raw/preview |
| T9 | 2026-11-30 | `store::database_path` and `engine::exports_dir`; writers keep create/chmod |
| T10 | 2026-11-30 | Atomic observability gate is a derived cache; registry stays authority |
| T11 | 2026-11-30 | Desktop DTOs kept; `test/protocol-types.test.mjs` pins shared fields |
| T13 | 2026-11-30 | Platform unit helpers; mac verified, Windows type-checked |

## Ready

No task is ready without a product or compatibility decision; see below.

## Decision needed

None open. ADR 0005 records the calls for input codes, path ownership, the
plugin gate, desktop view types, platform units and legacy wire fields.

## Rejected or deferred

| ID | Finding | Decision |
|---|---|---|
| T16 | Merge `escape_html`, sanitizer attribute escaping and barcode XML escaping | Rejected: the three have different allow-lists and entities by design; a shared helper would move policy into the caller or hide an intentionally narrow escape. |
| T17 | Merge the two per-page PDF capture paths (`platform-mac/merge.rs`, `platform-win/host.rs`) | Deferred: the macOS path redraws each page onto the exact sheet to correct WebKit rounding; `pdf::concat` does not. Only the page-count check can be shared. |
| T18 | Move hashing helpers (`lock::hash_token`, engine `sha256_hex`) into one utility crate | Rejected: both are one-line calls into `sha2` with different inputs; a crate for that is a forwarding layer. |
| T15 | Keep legacy compatibility fields (`todayDoneSheets`, legacy lock spellings) | Kept until a major release: the field is part of a published wire shape with a named consumer; removal is a breaking change, not a governance pass. |
