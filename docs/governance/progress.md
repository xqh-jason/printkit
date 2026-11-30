# Governance progress

Evidence only: machine, commit, commands, pass counts and what was not run. A
round is complete when its callers are migrated, the replaced implementation
is deleted, and a gate or test would notice the regression.

(Default desktop/optimisation note: unless stated otherwise, commands ran on
this macOS arm64 workstation with the workspace target directory.)

## Baseline — 2026-11-30

- Base commit: `3030ee5` (`main`, `0.2.7-dev`).
- `cargo test --workspace --all-features`: **533 passed, 1 ignored, 44 suites**
  (target directory warm).
- Working tree clean. The first public release has not been cut; protocol and
  document schema version 1 are still additively changeable.

## Round 1 — one HTTP error envelope and typed codes — `6ea0652`

Scan found nine modules building `{"ok": false, "error": …}` and three
status→code tables with different fallbacks. `E_CONFIG` was emitted by the
plugin admin API but absent from `ErrorCode::ALL`, so no client could parse it.

Landed:

- `apps/printkit/src/service/error.rs`: the only envelope builder, one
  status→code table, one code→status fallback, wire-code parsing.
- Migrated `admin`, `exports`, `observability`, `plugins`, `print_batch`,
  `records`, `ws`, the JSON catcher and the CLI exit table.
- `ErrorCode::Config` (wire spelling `E_CONFIG`) and `ErrorCode::from_wire` in
  `crates/protocol`.
- Gate 19: no hand-built HTTP envelope outside `service/error.rs`.
- Regenerated `schema/protocol-v1.json` and `packages/sdk-ts/src/types.ts`.

Evidence:

- `cargo test -p printkit -p printkit-protocol -p printkit-core -p printkit-engine
  --all-features`: **297 passed, 1 ignored** (14 suites).
- `cargo clippy -p printkit --all-features --all-targets -- -D warnings`: clean.
- `PRINTKIT_BIN=…/target/debug/printkit bash tests/scripts/pairing_e2e.sh`: OK
  (404/405 JSON envelope, CSRF, origin, export capability URL, drain).
- `… bash tests/scripts/plugins_concurrency.sh`: OK (E_CONFIG/detail, broken
  registry, CLI forwarding, offline E_CONNECT).
- Gate 18 selftest and page check: OK (12 pages).
- Not run: `scripts/gates.sh` end to end (gate 14 needs poppler and real PDF
  artefacts; gate 17 was covered only by the plugin script above), desktop build.

## Round 2 — enforce generated bindings and size budgets — `cb2ccf2`

Scan found C11's SDK drift claim was only true for `types.ts`/`limits.ts`
(the protocol test refuses stale copies) and false for `methods.ts`: `pnpm test`
ran `gen` first, overwriting a hand-edited file. C17's size budget existed as a
script but no CI job ran it.

Landed:

- `gen-methods.mjs --check`: compares the committed method table, never writes.
- Gate 5e: protocol binding test without `UPDATE_TS` plus `gen-methods --check`.
- SDK CI runs `check:generated` before the build; desktop CI runs `check:size`
  after the build.
- Corrected stale docs: the protocol table is 22 descriptors (hello plus 21
  request methods), not 17; the orphan probe is manual, not CI.

Evidence:

- `node packages/sdk-ts/scripts/gen-methods.mjs --check`: 22 method names match.
- `cargo test -p printkit-protocol --features typescript --test typescript`:
  **2 passed**.
- Gate 18 selftest and page check: OK; `bash -n scripts/gates.sh`: OK.
- Not run: desktop `check:size` (needs a fresh Vite build), GitHub CI.

## Round 3 — delete dead and shallow public API — 2026-11-30

The audit found public items with no caller outside their crate tests. The
crusts are unpublished; the binary is the product, so a public API that nothing
uses is maintenance weight, not a contract.

Landed:

- Removed `TextItem`/`Item::as_text`, `PageSpec::paper_name` and
  `Validated::into_document` from `core`.
- Removed `pdf::assemble`; narrowed `PdfDocument`, `PDF_MAGIC` and `is_pdf` to
  `pub(crate)`; made the test-only `append_content` `#[cfg(test)]`.
- Removed `schema::write_repository`; narrowed `render`, `repository_dir`,
  `document_schema` and `protocol_schema` to `pub(crate)`.
- `render::to_html`, `render_document` and `render_document_with` are
  test-only; the engine bench now measures `render_document_with_heights`.
- `barcode::minimum_quiet_zone_mm` is crate-internal and is the one quiet-zone
  derivation used by the warning and the SVG margin; negative module width is
  clamped once.

Evidence:

- `cargo test -p printkit-core -p printkit-render -p printkit-barcode
  -p printkit-pdf -p printkit-schema --all-features`: **124 passed** (12 suites).
- `cargo test --workspace --all-features`: **538 passed, 1 ignored, 44 suites**.
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`: clean.
- Rustdoc (`-D warnings -D missing_docs`) for core, render, barcode, pdf,
  schema and engine: clean.
- `cargo check --workspace --all-targets --all-features`: 0 errors, 0 warnings.
- Not run: `scripts/gates.sh` end to end; no PDF artefact check was repeated
  because the deleted functions were unreachable from a document.

## Round 4 — one PDF header, encryption test and depth limit — 2026-11-30

`preflight.rs` compared bytes to a literal `%PDF-`; `concat.rs`, `merge.rs` and
`preflight.rs` each declared `MAX_OBJECT_DEPTH`/`MAX_GRAPH_DEPTH = 64`; four
inline `trailer.get(b"Encrypt")` checks repeated the same rule.

Landed:

- `crates/pdf/src/lib.rs` owns `MAX_OBJECT_DEPTH`, `is_encrypted` and the
  existing `is_pdf`; the child modules import them.
- `preflight` uses `is_pdf` instead of its own header literal.
- The error mapping stays per caller (`EmbeddedProblem` vs `PdfError`); only the
  predicate and the limit are shared.

Evidence:

- `cargo test -p printkit-pdf --all-features`: **36 passed** (2 suites).
- `cargo check --workspace --all-targets --all-features`: clean.
- `cargo clippy -p printkit-pdf --all-targets --all-features -- -D warnings`:
  clean.
- Not run: the real-PDF gates 9/9b/9c; the change only replaces in-crate
  predicates and constants.

## Round 5 — one environment registry — 2026-11-30

`config.rs` claimed every source is parsed there, but four knobs were read in
their use sites (`PRINTKIT_ALLOW_PRIVATE_FETCH`, `PRINTKIT_RECORDS_SWEEP_SECS`,
`PRINTKIT_PLUGIN_LEASE_TTL_SECS`, `PRINTKIT_WS_IDLE_SECS`) and three platform
home variables were inline literals.

Landed:

- `apps/printkit/src/env.rs` owns every `PRINTKIT_*` name, `CONFIG_KEYS` and a
  debug-only `debug_secs` reader.
- `config.rs` aliases the names and reads platform defaults through
  `env::HOME`/`LOCALAPPDATA`/`XDG_DATA_HOME`, each compiled only on its target.
- Gate 20 rejects a `PRINTKIT_*` literal outside `env.rs`.
- `docs/environment.md` lists runtime, debug-only, platform, desktop and
  test-only variables with their scope; `docs/cli.md` and cli.zh-CN link it.
- C25 records the rule.

Evidence:

- `cargo test -p printkit --all-features`: **139 passed** (1 suite).
- `cargo clippy -p printkit --all-features --all-targets -- -D warnings`: clean.
- `cargo check --release -p printkit --all-features`: clean (debug knobs compile
  out, no unused constants).
- Gate 20 grep: no literal outside `env.rs`; gate 18 and CJK scan: OK.
- Not run: `scripts/gates.sh` end to end (gate 20 was run as its exact snippet).

## Round 6 — one date-bound parser — 2026-11-30

`logs.rs`, `stats.rs` and `service/observability.rs` each parsed
`YYYY-MM-DD`/RFC 3339 with its own helper; `stats` could overflow on
`--to 9999-12-31` because it added a day unchecked.

Landed:

- `apps/printkit/src/time_range.rs` owns `parse_date`, `parse_bound` and a
  typed `BoundError` (`Invalid` / `OutOfBounds`).
- `logs` keeps its relative-window parser but uses the shared bound first.
- `stats` formats the parsed instant back to RFC 3339 and maps both errors to a
  usage failure.
- `observability` maps the same errors to `E_PROTOCOL`; the "date is out of
  bounds" message is preserved without an unchecked add.

Evidence:

- `cargo test -p printkit --all-features`: **143 passed** (1 suite), including
  four new `time_range` tests (date-only, whole-day upper bound, RFC 3339 with
  an offset, malformed/out-of-range).
- `cargo clippy -p printkit --all-features --all-targets -- -D warnings`: clean.
- Not run: `stats --from/--to` end to end; the unit tests cover the parse and
  the store compares through `julianday`.

## Round 7 — one resolver for export reads and writes — 2026-11-30

Two resolvers claimed the same "stays under `<data-dir>/exports`" invariant;
the read side decoded a percent once and rejected trailing dots, the write
side did neither. The rules had already drifted.

Landed:

- `ExportPathError` gained `NotFound` (`E_NOT_FOUND`).
- `resolve(data_dir, value, ExportMode::{Write,Read})` owns the shared
  traversal and trailing-dot rules. `Write` creates and re-checks directories;
  `Read` canonicalises an existing regular file and creates nothing.
- The service keeps only the single percent-decode and capability-URL signing;
  `resolve_export_file` delegates to the engine.
- The facade re-exports `ExportMode` and `resolve_export_path`; ADR 0004 records
  the decision.

Evidence:

- `cargo test -p printkit-engine -p printkit --all-features`: **268 passed,
  1 ignored** (7 suites), including the existing read-path tests
  (`100%25.pdf`, `100%.pdf`, `100%2525.pdf`, trailing dot, symlink escape).
- `cargo clippy -p printkit-engine -p printkit --all-features --all-targets
  -- -D warnings`: clean.
- `PRINTKIT_BIN=…/target/debug/printkit bash tests/scripts/pairing_e2e.sh`: OK
  (export capability URL, escape refused with `E_SCHEMA`).
- Not run: `scripts/gates.sh` end to end.

## Round 8 — one event-sink factory — 2026-11-30

The one-shot CLI and `serve` each decided the log level, logs directory,
retention and `NullSink` fallback; the service additionally chose rotation and
the plugin gate. A factory in `cmd/mod.rs` now owns the sink construction; the
service keeps the one thing the CLI does not need: `GatedSink` and
`RotateOnOpen::No` while observability is off.

Landed:

- `event_sink(config, create_events, rotate)` is the only constructor of
  `JsonlSink`/`NullSink`; `sink_for` is the one-shot wrapper.
- `serve` passes `create_events = true` even while the plugin is off, so a
  later enable writes into the same sink; the gate drops events until then.

Evidence:

- `cargo test -p printkit --all-features`: **143 passed** (1 suite).
- `cargo clippy -p printkit --all-features --all-targets -- -D warnings`: clean.
- `PRINTKIT_BIN=…/target/debug/printkit bash tests/scripts/plugins_jsonl_retention.sh`:
  OK (off startup writes/rotates nothing; on resumes with a larger unique
  sequence).
- Not run: `scripts/gates.sh` end to end.

## Round 9 — gate 18 owner paths and plugin manifests — 2026-11-30

Gate 18 accepted only tokens starting with a repository root, so a page could
name `src/types.ts` or `service/error.rs` and a rename would not fail. Gates
12/13 iterated `crates/*` and `apps/*`, skipping `plugins/*` manifests.

Landed:

- `scripts/check-design-pages.py` reads each page's `Owner paths:` line and
  tries `<owner>/<token>` and `<owner>/src/<token>`; a file-suffixed token that
  resolves nowhere fails the gate. The selftest pins the owner candidate list.
- Gates 12/13 include `plugins/*/Cargo.toml`.
- The page's `exports/` directory shorthand is still skipped: a token ending in
  `/` is a directory reference, not a file.

Evidence:

- `python3 scripts/check-design-pages.py --selftest`: 7 cases OK.
- `python3 scripts/check-design-pages.py`: 12 pages, all paths and units.
- The gate 12/13 loops over every `crates/*`, `apps/*` and `plugins/*`
  manifest found no violation; `bash -n scripts/gates.sh`: OK.
- Not run: `scripts/gates.sh` end to end.

## Round 10 — downstream mapping and the pdf-only build — 2026-11-30

The first full gate run caught two consequences of earlier rounds: the i18n
gate found `E_CONFIG` missing from `packages/i18n/src/core.js`, and
`cargo check --no-default-features` found that `apps/printkit` used
`printkit-protocol` only as a `serve` optional dependency.

Landed:

- `E_CONFIG` maps to a new `error.code.E_CONFIG.title` key in both catalogues.
- `printkit-protocol` is a direct dependency of `apps/printkit`; it was already
  in the build graph through `printkit-schema`, so this adds no crate and no
  feature to the release binary.
- The `serve` feature no longer lists `dep:printkit-protocol`.
- The i18n scanner's stale `BusinessOverview.vue` dynamic-key entry was
  removed; the file does not exist and the template now uses explicit `t()`
  calls.

Evidence:

- `node packages/i18n/test/check.mjs`: **456 keys, 19 protocol codes**.
- `cargo check --manifest-path apps/printkit/Cargo.toml --no-default-features`:
  0 errors.
- `bash scripts/gates.sh`: OK (see final verification).

## Final verification — 2026-11-30

Commands run from the isolated worktree with the shared target directory:

- `cargo +nightly fmt --all -- --check`: clean.
- `cargo test --workspace --all-features`: **545 passed, 1 ignored, 44 suites**.
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`: clean.
- `RUSTDOCFLAGS='-D warnings -D missing_docs' cargo doc --workspace
  --all-features --no-deps`: clean.
- `bash scripts/gates.sh`: **ok, 0 allowed skips**, covering gates 0–20
  (format, raster/loopback bans, hygiene, deny, schema and SDK drift, feature
  matrix, geometry/table/render fidelity, pairing/WS/URL/lock/idle e2e,
  rustdoc, plugin e2e, design pages, error envelope and env registry).
- `node packages/i18n/test/check.mjs`: 456 keys, 19 protocol codes.
- `node packages/sdk-ts/scripts/gen-methods.mjs --check`: 22 method names.

Not run: the desktop Vite build and `check:size` (the CI desktop job runs them;
this workstation check did not build the UI), Windows hardware printing
(unchanged qualifier), and a real printer submission.

## Independent review — 2026-11-30

A read-only reviewer examined `3030ee5..HEAD` and found five issues; all were
fixed before the final run above. No finding was left as a follow-up.

1. **HTTP 400 reported `E_JOB_FAILED`.** The new status table omitted
   `BAD_REQUEST`, so records/observability validation failures changed code.
   Fixed with `BAD_REQUEST => E_SCHEMA` and a test; `PAYLOAD_TOO_LARGE` kept
   its arm.
2. **Plugin errors still wrote `"detail": null`.** `body` now filters a
   `Null` detail, so the documented "omitted" shape holds; the test covers
   `Some(Value::Null)`.
3. **Gate 5e could rewrite bindings and leave staging debris.** It now runs
   `env -u UPDATE_TS cargo test …`; the protocol test uses a `TempDir` guard,
   so a panic removes the staging directory.
4. **Gate 19 missed formatting variants.** It now matches
   `"ok"\s*:\s*false` and an error-only `json!({ "error"` macro, not one
   exact spacing.
5. **`env.rs` named nonexistent log levels.** The doc now lists `off`,
   `debug`, `info`, `usage-only`.

Evidence after the fixes:

- `cargo test --workspace --all-features`: **546 passed, 1 ignored, 44 suites**.
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`: clean.
- Rustdoc workspace with `-D warnings -D missing_docs`: clean.
- `bash scripts/gates.sh`: **ok, 0 allowed skips** (rerun after the fixes).
- `pairing_e2e.sh` and `plugins_concurrency.sh`: OK.
- `node packages/i18n/test/check.mjs` and `gen-methods --check`: OK.

## Round 11 — one CLI input reader — 2026-11-30

`pdf`, `print`, `raw` and `preview` each implemented the same `-`/file read
with its own `stdin` branch; only the failure code and the noun in the message
differed.

Landed:

- `apps/printkit/src/cmd/input.rs` owns `read(path, subject) -> Result<Vec<u8>,
  String>`; the caller passes the subject (`the input document …`) and maps the
  string to its own `Failure` code.
- The four call sites keep their existing codes and byte-for-byte messages,
  including raw's empty-payload check.

Evidence:

- `cargo test -p printkit --all-features`: **143 passed**.
- `cargo clippy -p printkit --all-features --all-targets -- -D warnings`: clean.
- `cargo check --manifest-path apps/printkit/Cargo.toml --no-default-features`:
  0 errors (the debug-only env knobs still warn in that profile).
- `bash scripts/gates.sh`: **ok, 0 allowed skips** (rerun after the change).

## Round 12 — remaining decisions executed — 2026-11-30

The user asked for the pending decisions to be taken and executed; ADR 0005
records each call.

Landed:

- Input read failures are `E_SCHEMA` (exit 2) in `pdf`, `print`, `raw` and
  `preview`; an empty raw payload is input, not usage.
- `printkit_store::database_path` and `printkit_engine::exports_dir` are the
  only joins for those paths; read-only commands still use `open_existing`.
- Desktop view types stay local, but `apps/desktop/test/protocol-types.test.mjs`
  pins every shared field against the generated SDK type.
- `crates/platform` owns mm/pt/CSS-px/inch conversions; macOS and Windows
  backends use them instead of literals.
- The plugin observability gate stays an atomic derived cache; `from_lock` and
  `change` are its only writers and both derive it from the registry.
- Legacy wire fields stay until a major release; removing them is breaking.

Evidence:

- `cargo test --workspace --all-features`: **546 passed, 1 ignored, 44 suites**
  (the platform conversion tests are new).
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`: clean.
- `node --test apps/desktop/test/protocol-types.test.mjs`: 1 passed.
- `cargo test -p printkit-platform --all-features`: 11 passed.
- Missing-file checks on the release binary: `pdf`, `raw`, `preview` all exit
  **2** with `E_SCHEMA` and the original message text.
- `bash scripts/gates.sh`: **ok, 0 allowed skips** (rerun after the changes).
- Not run: Windows hardware/unit execution (the crate is type-checked here;
  the Windows CI job runs its unit tests).

## Open rounds

See [`task-pool.md`](task-pool.md). The ready and decision pools are empty;
rejected or deferred items name their reasons.
