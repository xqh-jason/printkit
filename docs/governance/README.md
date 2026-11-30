# Architecture governance

The cross-cutting map for changing printkit without breaking a neighbour. One
page per subsystem lives in [`docs/subsystems/`](../subsystems/); this page
holds what no single subsystem owns: dependency direction, state ownership,
canonical sources and the governance loop.

The target state is the one this repository would have if it were written
today with the same requirements: one authority per concept, one implementation
per semantic, deep modules with narrow interfaces, and a gate for every rule a
future agent could otherwise re-break.

## Units and ownership

| Unit | Owns | Public interface |
|---|---|---|
| `crates/core` | Document, page and item types; limits; validation | `Document`, `Validated`, `limits` |
| `crates/render` | Document to one offline HTML string; sanitising; tables; SVG | `render_document_with_heights`, `RenderWarning` |
| `crates/barcode` | Symbology checks, quiet zone, SVG emission | `to_svg` |
| `crates/pdf` | PDF assembly, embedded-page preflight/merge, concatenation | `assemble`, `EmbeddedPdf`, `concat` |
| `crates/platform` | Render/printer traits and value types; fakes | `RenderHost`, `PrinterBackend`, `RenderSpec` |
| `crates/platform-mac`, `platform-win` | The two backends, one per target | trait implementations |
| `crates/engine` | Pipeline, render pool, print paths, URL fetch, export paths | `print_document_now`, `RenderPool`, `ExportResult` |
| `crates/store` | SQLite schema, settings, tokens, print records, statistics | `Store` |
| `crates/trace` | Events, redaction, JSONL sinks, read path | `Tracer`, `Sink`, `read_events` |
| `crates/protocol` | Wire envelopes, method table, error/warning codes | `METHODS`, `ErrorCode`, `ErrorBody` |
| `crates/schema` | Published JSON Schema generation | `write_to`, `published_dir` |
| `crates/plugin-api` | Plugin contract: manifest, hooks, service traits | `Manifest`, `Plugin`, `RecordStore` |
| `crates/plugin-host` | Registry file, state resolution, hook pool | `Registry`, `load`, `save` |
| `crates/facade` | The only platform choice and the public engine facade | `App`, `RenderPool`, re-exports |
| `apps/printkit` | CLI, loopback service, admin API, preview ownership | `printkit` binary |
| `apps/desktop` | Tauri console, sidecar lifecycle, pages | desktop bundle |
| `plugins/observability`, `plugins/records` | Built-in plugin behaviour | `Plugin` implementations |
| `packages/sdk-ts`, `packages/i18n` | TypeScript client; shared catalogue | npm packages |

## Dependency direction

Only the edges that matter for ownership are drawn. A missing edge is a
forbidden dependency, not an accident.

```mermaid
graph TD
  app[apps/printkit] --> facade[crates/facade]
  app --> engine[crates/engine]
  app --> protocol[crates/protocol]
  app --> store[crates/store]
  app --> schema[crates/schema]
  app --> phost[crates/plugin-host]
  app --> papi[crates/plugin-api]
  facade --> engine
  facade --> platform[crates/platform]
  facade --> mac[platform-mac]
  facade --> win[platform-win]
  facade --> trace[crates/trace]
  engine --> core[crates/core]
  engine --> render[crates/render]
  engine --> pdf[crates/pdf]
  engine --> platform
  engine --> store
  engine --> trace
  render --> core
  render --> barcode[crates/barcode]
  protocol --> core
  schema --> core
  schema --> protocol
  platform --> pdf
  mac --> platform
  win --> platform
  phost --> papi
  phost --> obs[plugins/observability]
  phost --> rec[plugins/records]
  obs --> papi
  rec --> papi
```

The leaves are `core`, `pdf`, `store`, `trace` and `plugin-api`: no IO policy,
no platform, no service. `apps/printkit` is the only bin target; `apps/desktop`
is a separate Cargo workspace and links no `printkit-*` crate.

## State ownership

| State | Owner (only writer) | Readers | Rule |
|---|---|---|---|
| `<data-dir>/printkit.db` | `crates/store` | service, `logs`, `stats`, `doctor` | One SQLite connection per process; read-only commands never migrate or chmod |
| `<data-dir>/logs/*.jsonl` | `crates/trace` sink | `logs`, `trace.tail` | Redaction runs before serialisation; a full channel drops and counts |
| `<data-dir>/plugins.toml` | `crates/plugin-host` under `plugins.lock` | service, CLI list | Service is the only writer; CLI forwards, except offline `plugin repair` |
| `<data-dir>/serve.lock` | `apps/printkit/src/service/lock.rs` | `preview`, `plugin`, `desktop` | One process per data directory and port |
| `<data-dir>/exports/` | `crates/engine` (write), service (read) | browser `<a href>` | Canonical path must stay under `exports/`; no symlink escape |
| `AppState` | `apps/printkit/src/service/mod.rs` | all HTTP/WS handlers | Built once; idempotency cache is shared by both transports |
| Desktop layout | `apps/desktop/src-tauri/src/layout.rs` | desktop shell | The shell never opens the database, logs or registry |
| Published schema | `crates/schema` | SDK generator, docs, clients | Hand editing fails gate 5 |

## Canonical sources

| Concept | Authority | Derived copies | Drift check |
|---|---|---|---|
| Document/page/item | `crates/core/src/document.rs`, `item.rs` | `schema/document-v1.json`, SDK types | gate 5, protocol test |
| Numeric limits | `crates/core/src/limits.rs` | schema attributes, `packages/sdk-ts/src/limits.ts` | gate 5e |
| Method table | `crates/protocol/src/methods.rs` | `schema/protocol-v1.json`, `src/methods.ts` | gate 5e, `verify.mjs` |
| Error/warning codes | `crates/protocol/src/code.rs` | schema enum, SDK `types.ts` | gate 5e |
| HTTP error envelope | `apps/printkit/src/service/error.rs` | every handler response | gate 19 |
| CLI exit status | `apps/printkit/src/error.rs` | `--json` failure output | unit tests |
| User-facing strings | `packages/i18n/catalog/*.json` | desktop pages | gate 5d |
| Environment names | `apps/printkit/src/env.rs` | `docs/environment.md` | gate 20 |
| Gates | `scripts/gates.sh` | CI build job | CI runs the same script |

## Governance loop

1. Scan the tree and gates; collect evidence, not opinions.
2. Name the duplication or coupling and its real callers.
3. Compare candidate moves by total complexity, including test and doc cost.
4. Establish the baseline: the narrowest tests that cover the behaviour.
5. Migrate every caller and delete the replaced implementation in one commit.
6. Update the subsystem page, `docs/code-standards.md` and an ADR when a rule
   changed.
7. Add or extend a gate so the same drift cannot return.
8. Record the result in [`progress.md`](progress.md) and move the task in
   [`task-pool.md`](task-pool.md).

A change that adds an abstraction but leaves old callers in place is not a
round; it is a second implementation.

## Records

- [`progress.md`](progress.md) — baseline, completed rounds and evidence.
- [`task-pool.md`](task-pool.md) — ranked work, including decisions that need
  the product owner.
- [`decisions/`](decisions/) — one ADR per structural decision.
