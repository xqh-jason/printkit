# Governance task pool

Ranked by value divided by risk. `Ready` means the call sites and tests are
understood; `Decision` means a product or compatibility call is needed first.
Every task names its evidence; a task without a caller analysis is not ready.

## Ready

| ID | Priority | Finding | Evidence | Next move |
|---|---|---|---|---|
| T3 | P1 | Dead or shallow public API in `core`, `pdf`, `schema`, `render` | `TextItem`/`Item::as_text`, `PageSpec::paper_name`, `Validated::into_document`, `pdf::assemble`, `PdfDocument::append_content`, `schema::write_repository`, `render_document`/`render_document_with`; no workspace caller outside tests | Delete or narrow to `pub(crate)`; run `cargo check --workspace --all-targets` and rustdoc |
| T4 | P1 | PDF knowledge duplicated inside `crates/pdf` | `preflight.rs` repeats `b"%PDF-"` instead of `lib.rs` `is_pdf`; `MAX_OBJECT_DEPTH = 64` in `concat.rs`, `merge.rs`, `preflight.rs`; four inline `/Encrypt` checks | One `is_pdf`, one depth constant, one `is_encrypted` predicate; keep the error mapping per caller |
| T5 | P1 | Environment variables bypass `config.rs` | `PRINTKIT_ALLOW_PRIVATE_FETCH` (`cmd/mod.rs`), `PRINTKIT_RECORDS_SWEEP_SECS` (`cmd/serve.rs`), `PRINTKIT_PLUGIN_LEASE_TTL_SECS` (`service/plugins.rs`), `PRINTKIT_WS_IDLE_SECS` (`service/ws.rs`); `HOME`/`LOCALAPPDATA`/`XDG_DATA_HOME` bypass `ConfigEnv` | Add one `env` module listing every variable and its scope; a gate rejects a raw `PRINTKIT_*` read outside it; document test-only knobs |
| T6 | P1 | Two `exports/` path resolvers, rules already drifted | Write: `crates/engine/src/export_path.rs` (`resolve`); read: `apps/printkit/src/service/exports.rs` (`resolve_export_file`, single percent-decode, trailing-dot refusal) | One resolver with `Mode::{Write,Read}`, exposed through `facade`; preserve the read-side filename semantics and its tests |
| T7 | P1 | Three date-range parsers with different semantics | `cmd/logs.rs` (`parse_date`/`parse_since`), `cmd/stats.rs` (`parse_date`/`parse_bound`), `service/observability.rs` (`parse_bound`) | One `parse_date_bound(value, end_of_day)` plus a separate relative-window parser; keep date-only = UTC midnight |
| T12 | P2 | Trace sink construction duplicated | CLI `cmd/mod.rs` `sink_for`; service `cmd/serve.rs` `JsonlSink::with_retention_opts` + `GatedSink` | One factory that takes rotation and the observability gate; one-shot CLI keeps `RotateOnOpen::No` |
| T14 | P2 | Gate 18 ignores page-relative paths; gates 12/13 skip `plugins/*` | `scripts/check-design-pages.py` only accepts tokens starting with a root; `gates.sh` 12/13 iterate `crates/*` and `apps/*` only | Resolve a relative token against the page's owner paths; include `plugins/*/Cargo.toml` in the manifest and license checks |

## Decision needed

| ID | Priority | Finding | Evidence | Why it needs a decision |
|---|---|---|---|---|
| T8 | P1 | Four document/byte input loaders with different failure codes | `cmd/pdf.rs` (`E_JOB_FAILED`), `cmd/print.rs` (`E_SCHEMA`), `cmd/raw.rs` (`E_JOB_FAILED`), `cmd/preview.rs` (`E_JOB_FAILED`) | Whether a missing input file is an input error (exit 2) or a local IO failure (exit 3) is user-visible; unify the loader, decide the code per command |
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
