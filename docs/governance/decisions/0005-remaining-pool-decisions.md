# ADR 0005 — decisions on the remaining governance pool

- Status: accepted, 2026-11-30
- Scope: CLI input failures, data-directory paths, plugin gates, desktop view
  types, platform units, legacy wire fields

## Decisions

### Input failures are `E_SCHEMA` (exit 2)

A missing or unreadable input file, a failed stdin read and an empty raw
payload are input errors, not job failures. `pdf`, `print`, `raw` and `preview`
all map the shared `cmd::input` error to `Failure::schema`; the loader still
lets each caller choose the message subject. Exit 3 is reserved for a failure
after a job was accepted.

### Path owners are explicit

- `printkit_store::database_path(data_dir)` is the only `<data_dir>/printkit.db`
  join; read-only commands still open with `Store::open_existing`.
- `printkit_engine::exports_dir(data_dir)` is the only `<data_dir>/exports`
  join; the service resolver and purge call it instead of joining a literal.
- Creation and `0700` restriction stay with the writer that creates the
  directory (`Store::open`, `ServeLock`); read-only paths do not create.

### The plugin gate is a derived cache

`PluginsState.observability` is an `AtomicBool` read by `GatedSink` on the trace
path. The registry remains the authority; `from_lock` and `change` are the only
writers and both set the atomic from the resolved registry. `mark_records_failed`
touches only the records plugin, which the gate does not represent. A future
writer must update the gate in the same critical section.

### Desktop view types stay, with a contract test

The desktop keeps its own Tauri command DTOs because some views add admin-only
shapes and the SDK package is not a build dependency of the shell. The shared
wire fields are pinned by `apps/desktop/test/protocol-types.test.mjs`, which
fails when a view field drifts from the generated type (`todayDoneSheets` is the
one documented omission).

### Platform units live in `printkit-platform`

`MM_PER_INCH`, `mm_to_pt`, `pt_to_mm`, `mm_to_css_px`, `css_px_to_mm`,
`mm_to_px`, `mm_to_inch` and `inch_to_mm` are the only conversions. The macOS
and Windows backends use them instead of repeating `25.4`, `72` and `96`.

### Legacy wire fields stay until a major version

`todayDoneSheets` and the legacy lock spellings are part of a already-published
shape with a named consumer; removing them is a breaking wire change. They are
kept, documented as deprecated, and their removal belongs to a major release,
not this governance pass.

## Consequences

- Exit codes for bad input become consistent at 2; a script that relied on 3 for
  a missing file must read `docs/cli.md` again.
- A path literal outside the two helpers is now review debt, not a second
  authority.
- The desktop test suite gains one pure contract test and no new dependency.
- Windows unit helpers are compiled and unit-tested in the Windows CI job; this
  workstation only type-checks the crate.
