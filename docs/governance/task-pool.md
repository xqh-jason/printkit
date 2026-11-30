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

## Ready

No task is ready without a product or compatibility decision; see below.

## Decision needed

| ID | Priority | Finding | Evidence | Why it needs a decision |
|---|---|---|---|---|
| T8 | P1 | Input loader is now shared, but per-command failure codes still differ | `apps/printkit/src/cmd/input.rs`; `cmd/pdf.rs`/`cmd/raw.rs` map to `E_JOB_FAILED`, `cmd/print.rs` to `E_SCHEMA`, `cmd/preview.rs` to `E_JOB_FAILED` | Decide whether a missing input file is an input error (exit 2) or a local IO failure (exit 3) per command; the implementation no longer blocks that decision |
| T9 | P1 | Data-directory creation/permission and layout strings spread across layers | `config.rs`, `store::open`, `service/lock.rs`, `cmd/serve.rs` create/chmod; `DB_FILE`, `exports`, `diagnostics`, `logs` joined in four modules | Read-only commands must not create or chmod a directory; a `DataDir` module needs that rule stated |
| T10 | P1 | Plugin enabled state has four representations | `PluginsState.observability` atomic, `registry: RwLock`, CLI file read, records sub-state | Atomic gate is cheaper on the print path; make the registry the source and keep the atomic as a cache only if the transition is proven atomic |
| T11 | P2 | Desktop types duplicate SDK generated types | `apps/desktop/src/types.ts` vs `packages/sdk-ts/src/types.ts` for `Printer`, `Paper`, `RecordView`, `RecordsSummary`, `TraceEventView` | Linking `@printkit/sdk` into the desktop bundle changes dependency direction and bundle budget; type-only import is likely but must be measured |
| T13 | P2 | Platform unit conversion literals repeated per backend | `platform-mac/print.rs`, `platform-mac/preview.rs`, `platform-win/host.rs`, `platform-win/preview.rs` | Windows cannot be compiled on this workstation; the helper can land with macOS verification and a Windows-CI-only claim |
| T15 | P3 | Legacy compatibility fields remain (`todayDoneSheets`, legacy lock spellings) | `crates/plugin-api/src/service.rs`, `apps/desktop/src-tauri/src/lifecycle.rs` | Keep only with a named consumer and a removal release; otherwise delete before the first public release |

## Rejected or deferred

| ID | Finding | Decision |
|---|---|---|
| T16 | Merge `escape_html`, sanitizer attribute escaping and barcode XML escaping | Rejected: the three have different allow-lists and entities by design; a shared helper would move policy into the caller or hide an intentionally narrow escape. |
| T17 | Merge the two per-page PDF capture paths (`platform-mac/merge.rs`, `platform-win/host.rs`) | Deferred: the macOS path redraws each page onto the exact sheet to correct WebKit rounding; `pdf::concat` does not. Only the page-count check can be shared. |
| T18 | Move hashing helpers (`lock::hash_token`, engine `sha256_hex`) into one utility crate | Rejected: both are one-line calls into `sha2` with different inputs; a crate for that is a forwarding layer. |
