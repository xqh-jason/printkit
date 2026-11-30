# engine

Orchestration: take a validated document, render HTML, drive the platform
renderer, assemble PDF, submit to a printer and emit trace events.

Owner paths: `crates/engine`.

## Responsibilities

- Own the render pool: K renderer instances, one single-flight worker per
  instance, one bounded queue, per-instance crash isolation. The pool is the
  only place that decides how many renders run at once.
- Own the print paths: single document, batch (parallel render, merge, one
  spooler job), finished PDF passthrough, and raw device bytes.
- Validate and resolve `output.path` exports inside `exports/`, never outside.
- Fetch URL bodies under the configured policy (scheme, host allow-list, size
  ceiling, no proxy inheritance) when the `url-fetch` feature is on.
- Record one print per submitted job through a `UsageRecorder`, which the
  service wires to `store`; the engine does not depend on `store`.
- Emit trace events for every stage it drives.

## Boundaries

- No platform choice: `facade` injects the platform implementation. The engine
  talks to `platform::RenderHost` and `platform::PrinterBackend` only.
- No PDF object detail: font embedding, XObjects and object numbers stay in
  `crates/pdf`.
- No persistence and no HTTP: batching, queueing and rendering only. The
  service layer owns auth, routes and sessions.
- No unconditional TLS: `url-fetch` is optional precisely so a `pdf`-only
  build carries no TLS stack.

## Source map

| Path | Behaviour |
|---|---|
| `crates/engine/src/lib.rs` | `export_pdf`, `prepare_preview`, `reserve_print`, `UsageRecorder`, warnings |
| `crates/engine/src/pool.rs` | `RenderPool`, `PoolConfig`, job ids, phases, outcomes, hooks |
| `crates/engine/src/print.rs` | `begin_print_pdf`, `begin_print_batch`, `print_*_now`, batch parts and merge |
| `crates/engine/src/fetch.rs` | `Fetcher`, `FetchPolicy`, `MAX_DOCUMENT_FETCH_BYTES` |
| `crates/engine/src/export_path.rs` | `exports_dir`, `resolve` with `ExportMode::{Write,Read}`: both confined to `exports/` |
| `crates/engine/src/raw.rs` | `raw_send_now`, `begin_raw_send` |

## Invariants

- One renderer instance never runs two renders at once; parallelism comes from
  the number of instances, because the underlying WebView cannot be re-entered.
- A batch is all-or-nothing: render every part, merge, then submit once. A
  partial batch must not reach the spooler.
- A renderer crash is reported as a typed failure for that job and does not
  poison the queue or the other instances.
- URL fetching never borrows an environment proxy and never exceeds the byte
  ceiling; an oversized or disallowed body fails the document, not the process.
- Export resolution rejects `..`, absolute paths and components ending in a
  dot; `Write` creates directories inside `exports/`, `Read` requires an
  existing regular file and creates nothing. A document cannot write outside
  its export directory.
- `<data_dir>/exports` is produced by `exports_dir`; the service resolver and
  purge use it instead of joining a literal.

## Verification

```sh
cargo test -p printkit-engine --all-features
bash tests/scripts/render_pool_e2e.sh
bash tests/scripts/url_fetch_guard.sh
bash tests/scripts/lock_race.sh
```

Gate 14 covers geometry and table fit; gate 15 covers the service-level URL
guard and lock race. `cargo bench -p printkit-engine` provides the batch and
render numbers quoted in `tests/baseline/perf.md`.

## Change log

- 2026-11-30: `exports_dir` is the only exports-path join.
- 2026-11-30: one resolver for writes and reads; the service's second
  canonicalisation and traversal loop was deleted.
- 2026-11-25: page created. Pool, batch and export invariants written from the
  current implementation and its acceptance scripts.
