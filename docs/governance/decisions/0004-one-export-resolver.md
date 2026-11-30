# ADR 0004 — one resolver for export writes and reads

- Status: accepted, 2026-11-30
- Scope: `crates/engine/src/export_path.rs`, `apps/printkit/src/service/exports.rs`

## Context

`exportPdf` writes went through `crates/engine/src/export_path.rs`, which
created directories, rejected traversal and re-checked symlinks after every
`create_dir`. The HTTP read path under `/exports` had a second resolver with
its own traversal loop and canonicalisation. The rules had drifted: the read
side rejected trailing-dot components and decoded a percent once; the write
side did neither. Both claimed the same invariant: a path stays under
`<data-dir>/exports`.

## Decision

- `ExportPathError` gains `NotFound` (`E_NOT_FOUND`).
- `resolve(data_dir, value, ExportMode::{Write,Read})` owns the shared rules:
  non-empty, relative, no `.`/`..`, no component ending in a dot.
- `Write` keeps the create-and-recheck path and returns a canonical parent plus
  the file name. `Read` canonicalises the target, requires it to stay under the
  canonical `exports/`, and requires a regular file; it creates nothing.
- The HTTP handler keeps only the single percent-decode and capability-URL
  signing; it calls the engine resolver in `Read` mode.
- The facade re-exports `ExportMode` and `resolve_export_path`.

## Alternatives rejected

- Keep the read resolver separate and share only a component helper: the
  canonicalisation and error mapping are the security-relevant part, and a
  helper would leave two owners of the same invariant.
- Move URL decoding into the engine: percent decoding is an HTTP concern; the
  engine should receive the decoded path.
- Allow a symlinked `exports/` on read because the canonical target starts with
  the canonical prefix: the write side already treats the prefix as owned by
  `<data-dir>/exports`; one rule is easier to reason about.

## Consequences

- A write path ending in a dot is now refused; Windows would otherwise alias it
  to the same file without the dot. This is a narrowing, not a compatibility
  break, for a path no normal client generates.
- A missing export file is `NotFound` and yields `E_NOT_FOUND`; an invalid path
  stays `E_SCHEMA` and a filesystem failure stays `E_JOB_FAILED`.
- The read handler has no filesystem logic left except the capability signature
  and the content headers.
