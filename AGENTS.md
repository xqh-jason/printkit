# AGENTS.md

Process details live in `CONTRIBUTING.md`; this file is the short version a coding agent needs.

## Delivery
- Every change ends with evidence: the machine, the files or suites covered, the pass count,
  which failures already existed on the base commit, and what was **not** run.
  "Done" without that is not done; if nothing was verified, say so.
- Rust: `cargo test --workspace --all-features`. Desktop: `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml`.
- Leave nothing behind: no background processes, scratch scripts, debug output or commented-out code.

## Scope
- One change, one subsystem. If a fix needs another subsystem, say so and stop instead of expanding scope.

## Design pages, standards, lessons
- `docs/subsystems/` has one page per subsystem: responsibilities, boundaries, source map,
  invariants, verification, change log. A behaviour change updates that page **in the same commit**.
  Read the page before editing the subsystem; gate 18 fails when a page points at a missing path,
  when a page is unlisted, or when a crate, app or package has no page.
- `docs/code-standards.md` holds hard rules, each with the incident behind it. Do not add a rule
  without evidence, and do not remove a qualifier (for example "Windows is implemented but not
  verified on hardware") without the run that justifies it.
- `docs/LESSONS.md` records what broke. Add one entry per incident with the evidence and a
  `Seen:` count; the third independent occurrence is promoted into `docs/code-standards.md`.
- Gate on the artefact, not on a display signal: a webview snapshot or screenshot is not
  evidence about a produced PDF.

## Repository
- Rust workspace: `crates/*`, `plugins/*`, `apps/*` (`apps/desktop` is excluded and built with pnpm).
- `origin` is the only public repository: `https://github.com/xqh-jason/printkit.git`.
  There is no private mirror any more; do not push private history.
- English only, except `README.zh-CN.md`, `docs/cli.zh-CN.md`, `docs/web-integration.zh-CN.md`.
