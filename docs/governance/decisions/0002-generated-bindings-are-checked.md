# ADR 0002 — generated bindings are checked, not regenerated, in CI

- Status: accepted, 2026-11-30
- Scope: `scripts/gates.sh`, `packages/sdk-ts`, `.github/workflows/ci.yml`

## Context

`C11` claimed gate 5, the protocol test, `verify.mjs` and `test:types` catch
generated-file drift. Two holes existed:

- `pnpm --dir packages/sdk-ts test` ran `gen` before `verify.mjs`, so a
  hand-edited `methods.ts` was overwritten and the test passed. The only
  non-mutating comparison (`check:types`) was not called by CI or gates.
- `apps/desktop/scripts/check-size.mjs` enforced `C17`, but only a local
  `check:size` script existed; no CI job ran it, and one desktop test merely
  grepped the script text.

## Decision

- `gen-methods.mjs --check` builds the expected file and compares it; it never
  writes. `pnpm --dir packages/sdk-ts check:generated` is the package entry.
- Gate 5e runs the protocol binding test **without** `UPDATE_TS` (it refuses
  stale `types.ts`/`limits.ts`) and then `gen-methods --check`.
- The SDK CI job runs `check:generated` before its build; the desktop CI job
  runs `check:size` after `build`.

## Alternatives rejected

- Generate into a temporary directory: `ts-rs` export path and the method
  generator both target `src/`, and a temporary copy would not prove the
  committed file is correct.
- Keep `gen && git diff`: that mutates the working tree and, in CI, hides which
  file was stale until the diff is read; the non-mutating check names it.
- Add the desktop build to `gates.sh`: gates are backend/acceptance checks and
  do not provision pnpm; the desktop job already installs and builds.

## Consequences

- A stale generated file fails before a build can overwrite it.
- A size-budget regression fails the desktop job, not only a manual run.
- The local gate is slower by one protocol test compile; the target directory
  is shared with the workspace test run.
