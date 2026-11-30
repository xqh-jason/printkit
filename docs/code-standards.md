# Code standards

Hard rules for this repository. Every rule carries the incident that produced
it; a rule without evidence is a preference and does not belong here. When a
rule is promoted from `LESSONS.md`, the entry gains a `Promoted` line and the
check that now enforces it.

A gate number refers to `scripts/gates.sh`. A CI job name refers to
`.github/workflows/ci.yml`.

## Evidence and delivery

**C1. A change ends with checkable evidence.** State the machine, the suites or
files covered, the pass count, which failures already existed on the base
commit, and what was not run. "Done" without that is not done.
Evidence: a CI-only fix that cannot be reproduced locally must say so, or the
next reader assumes the local suite was green for it.

**C2. A skipped gate is not a pass.** `gates.sh` prints `skip` for a gate whose
input or tool is missing and fails on any skip outside the allow-list.
Evidence: the skip list at the end of `scripts/gates.sh`.

**C3. A capability that was never exercised is described as unverified.** The
Windows platform path is implemented, not verified on hardware; the Windows CI
job runs unit tests only and its comment says a green run is not a claim about
printing. Do not remove the qualifier without a device run.
Evidence: `windows` job comment in `ci.yml`; `crates/platform-win/Cargo.toml`
description.

## Failures and tests

**C4. A test that fails on `main` is fixed now.** It is not quarantined, not
marked ignored and not moved to a "known failures" list.
Evidence: release hygiene; a red `main` makes every following commit's evidence
unreadable.

**C5. Test observable behaviour, not wiring.** No assertions on copied strings,
mock echoes or internal call order. Boundaries, invariants and error paths are
the targets.
Evidence: `CONTRIBUTING.md` "Commits and pull requests".

**C6. Do not test a race by assuming it already happened.** A timing assertion
that assumes a worker dequeued before `drop` is flaky on a loaded runner.
Evidence: the hook-drop test that timed `drop()` and assumed dequeue, fixed in
commit `9ea2c78`.

## Gate scripts

**C7. Never write `! grep` in a `set -e` script.** `set -e` exempts commands
whose status is inverted, so the gate silently passes. Collect output into a
variable, then test the variable.
Evidence: gates 1–3 and the `cargo metadata` check were no-ops in the first
gate draft (architecture page rev 9); the current script uses collected
variables throughout.

**C8. Do not pipe `cargo tree` into `grep -q`.** With `pipefail`, a match makes
`grep` exit early, the upstream takes `SIGPIPE` and the pipeline reports 141, so
`tree_has && exit 1` never fires.
Evidence: architecture page rev 10; `tree_has` in `scripts/gates.sh` now reads
the tree into a herestring.

**C9. A pair of `grep -v` filters is OR, not AND.** Two exclusions in sequence
exempt a line that matches either one. The single raster exception is checked in
two separate directions: raster outside `gdi.rs`, then an unmarked raster line
inside it.
Evidence: gate 1; architecture page rev 10.

**C10. Check the direction you actually mean, and match on boundaries.** The
schema rule forbids `core`/`render`/`engine`/`protocol` depending on
`crates/schema`; the reverse edge is legitimate and would make the gate red from
day one. The same applies to string matchers: a substring check lets
`crates/platform` be satisfied by `crates/platform-mac`, so a coverage rule must
compare path boundaries, not substrings.
Evidence: architecture page rev 10; gate 18's `is_covered` and its `--selftest`.

## Contracts

**C11. Generated files are never hand-edited.** `schema/`, the SDK's
`types.ts`/`methods.ts`/`limits.ts` and the legal notices are produced by their
generator; gate 5e, the protocol test, `verify.mjs` and `test:types` catch drift.
Evidence: `CONTRIBUTING.md` "Generated files".

**C12. Additive over breaking inside a published version.** Protocol version 1
and document schema version 1 stay compatible within the major version; a
removal before the first public release is a pre-release change and is called
out as such.
Evidence: `CONTRIBUTING.md` "Versioning".

**C13. One binary.** `apps/printkit` is the only bin target; a second product
needs a release-page decision first.
Evidence: gate 7 counts real bin targets; architecture forbidden edge 10.

## Boundaries

**C14. Dependency edges are checked by the dependency graph, not by source
grep.** Grepping for `printer` hits `@media print`, `print-color-adjust` and
`page-break-before`; the graph check is a fact about the build.
Evidence: architecture rev 5 replaced the render-grep gate with `cargo tree`.

**C15. The platform layer does not know the document model.** It receives a PDF
or HTML plus parameters. The compiler cannot enforce this one, so review does.
Evidence: architecture forbidden edge 3; `crates/platform` public types.

**C16. Refuse before merging.** An embedded PDF is preflighted (encryption,
structure, page count) and refused with a stable code; malformed bytes never
reach the renderer.
Evidence: `crates/pdf/src/preflight.rs`; errors surfaced as
`E_PDF_ENCRYPTED` / `E_UNSUPPORTED` / `E_SCHEMA`.

## Budgets and claims

**C17. A size budget is met, not raised.** A chunk over budget means the code
changed shape, not that the number was wrong.
Evidence: `apps/desktop/scripts/check-size.mjs` asserts per-entry and
per-async-chunk budgets.

**C18. A performance regression over 20% on a single page is investigated
before a release.** The benchmarks do not block CI; the release record does.
Evidence: `tests/baseline/perf.md` and the bench targets in `crates/engine` and
`crates/pdf`.

## Printing and logging

**C19. Observability never changes a print result.** A full log channel drops
events and counts them; a write failure warns once; neither returns an error
into the print path.
Evidence: `crates/trace/src/sink.rs`; architecture forbidden edge 23.

**C20. Logs never carry document content.** Metadata only, redacted at the
write entry point in a fixed order.
Evidence: `crates/trace/src/event.rs` (`FieldKey`) and the sink's redaction
path.

## Plugins

**C21. Core printing works with every plugin disabled.** A plugin is an
enhancement; its failure is fail-open and its absence is a supported state.
Evidence: gate 17, `tests/scripts/plugins_core_only_e2e.sh`.

**C22. A plugin may depend only on `printkit-plugin-api`.** Not `core`, not
`engine`, not another plugin.
Evidence: gate 6c.

## Verification of a claim

**C23. Gate on the artefact you ship, not on a display signal.** A webview
snapshot, a screenshot or a compositor frame is not evidence about a PDF.
Evidence: `4107bb1` gated capture on sampled snapshot pixels, and `7d32048`
removed that guard because a snapshot is not an oracle for the render tree
`createPDF` paints.

## Service HTTP

**C24. One HTTP error envelope.** Every JSON failure on `serve` is
`{"ok": false, "error": {code, message, detail?}}` built by
`apps/printkit/src/service/error.rs`; a handler may choose its status and
domain detail, not the shape. Gate 19 rejects a hand-built envelope and
`ErrorCode::from_wire` is the only string-to-code parser.
Evidence: nine modules built the same object and three status→code tables had
different fallbacks before the 2026-11-30 consolidation; `E_CONFIG` was
emitted by the plugin API but missing from `ErrorCode::ALL`.

## Configuration

**C25. Environment names live in one registry.** `apps/printkit/src/env.rs`
holds every `PRINTKIT_*` name the binary reads; `config.rs` aliases them and
debug-only knobs are read through `env::debug_secs`. Gate 20 rejects a literal
in a use site, and `docs/environment.md` lists every variable with its scope.
Evidence: four knobs bypassed `config.rs` (private-fetch, retention sweep,
plugin lease, WebSocket idle) and `HOME`/`LOCALAPPDATA`/`XDG_DATA_HOME` were
read as inline literals before the 2026-11-30 registry.
