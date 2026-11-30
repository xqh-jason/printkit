# Subsystem design pages

One page per externally observable subsystem. A page is the shortest thing a
coding agent can read to change that subsystem without breaking a neighbour.
It is not a tutorial and not a changelog: the user-facing guides stay in
`docs/cli.md`, `docs/web-integration.md` and `docs/release-checklist.md`.

## The rule

A behaviour change updates the page for the subsystem it changes **in the same
commit**. A page that no longer describes the code is a bug: gate 18 fails when
a page points at a path that does not exist, when a workspace unit has no page,
or when a page is missing from the index below.

Pages link to directories and files, never to line numbers: line numbers rot on
the next commit and turn a review into a diff hunt.

## Index

| Page | Owns | What it answers |
|---|---|---|
| [core-document-model.md](core-document-model.md) | `crates/core`, `crates/schema`, `schema/` | What a document is, what is validated, what the published JSON Schema is generated from |
| [render.md](render.md) | `crates/render`, `crates/barcode` | How a validated document becomes one HTML string, including tables and SVG |
| [pdf.md](pdf.md) | `crates/pdf` | How HTML output becomes a PDF, how embedded PDFs are merged, what preflight refuses |
| [engine.md](engine.md) | `crates/engine` | The pipeline, the render pool, batching, URL fetching and export paths |
| [platform.md](platform.md) | `crates/platform`, `crates/platform-mac`, `crates/platform-win` | The two platform traits, the macOS and Windows implementations, the raster exception |
| [protocol.md](protocol.md) | `crates/protocol` | Wire envelopes, the frozen 22-descriptor table, error and warning codes, scopes |
| [cli-service.md](cli-service.md) | `apps/printkit`, `crates/facade` | Subcommands, the loopback service, admin API, single-instance lock, preview ownership |
| [store.md](store.md) | `crates/store` | SQLite schema, settings, authorisations, `print_record` and statistics |
| [trace.md](trace.md) | `crates/trace` | Trace events, JSONL sinks, rotation, redaction and the read path |
| [plugins.md](plugins.md) | `crates/plugin-api`, `crates/plugin-host`, `plugins/*` | The manifest contract, the registry file, hooks, leases and the built-in plugins |
| [desktop.md](desktop.md) | `apps/desktop` | The Tauri console: sidecar lifecycle, pages, HTTP-only coupling to the service |
| [packages.md](packages.md) | `packages/sdk-ts`, `packages/i18n` | The TypeScript SDK and the shared i18n catalogue; both are pnpm packages, not crates |

## Page shape

Every page carries these sections, in this order:

1. `## Responsibilities` — what the subsystem is accountable for.
2. `## Boundaries` — what it must not do, and which rule enforces that.
3. `## Source map` — a table of paths and the behaviour that lives there.
4. `## Invariants` — the facts a change must preserve, with the gate or test
   that catches a violation.
5. `## Verification` — the exact commands to run, written so they can be pasted.
6. `## Change log` — dated entries, newest first, one line each.

## Adding a page

Add the file, add the index row, and run gate 18. A new crate or app with no
page fails the gate, so the index cannot drift behind the workspace.
