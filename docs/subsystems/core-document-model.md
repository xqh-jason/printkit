# core-document-model

The document contract: the Rust types a caller writes, the limits they are
checked against, and the JSON Schema published from those same types.

Owner paths: `crates/core`, `crates/schema`, `schema/`.

## Responsibilities

- Define `Document`, `Page`, `Item` and their parameter structs with serde and
  schemars derives, so one definition is both the runtime parser and the
  published schema.
- Validate a parsed document and return `Violation`s carrying a stable code,
  a JSON pointer and a human message. No IO, no rendering, no platform types.
- Own every numeric limit in `limits.rs` and expose them to the schema and the
  TypeScript SDK so three copies cannot disagree.
- Generate `schema/document-v1.json` and `schema/protocol-v1.json`.

## Boundaries

- No IO dependency of any kind (`std::fs`, `reqwest`, `rusqlite`). Gate 13 plus
  `cargo deny` and the dependency graph keep the crate a leaf.
- No knowledge of printers, HTML, PDF or the service. Anything platform-shaped
  belongs in `crates/platform` or `crates/engine`.
- No hand-written schema. `cargo run -p printkit -- schema --out schema` is the
  only producer; gate 5 diffs the committed copy against fresh output.

## Source map

| Path | Behaviour |
|---|---|
| `crates/core/src/document.rs` | `Document`, `Page`, `PageSpec`, `Margins`, `PrinterSpec`, `OutputSpec`, `DOCUMENT_VERSION` |
| `crates/core/src/item.rs` | `Item` variants, text/HTML/image/PDF/barcode styles and their enums |
| `crates/core/src/units.rs` | `Length` newtype (`Mm`), the only accepted coordinate unit |
| `crates/core/src/limits.rs` | Page, item, byte, table, fetch and font limits, re-exported to the SDK |
| `crates/core/src/validate.rs` | Cross-field validation and the `E_SCHEMA` / `E_PDF_ENCRYPTED` / `E_UNSUPPORTED` codes |
| `crates/core/src/parse.rs` | `parse`, `validate_bytes`, `DocumentError`: the bytes-to-`Validated` path |
| `crates/core/src/validated.rs` | `Validated`, the type that proves validation already ran |
| `crates/core/src/schema_ext.rs` | Schema-only keywords (positive lengths, conditional requirements) |
| `crates/schema/src/lib.rs` | Schema rendering and repository write |

## Invariants

- A `Validated` value can only be produced by `validate_bytes`; code that takes
  a `Document` for rendering takes `Validated` instead.
- Unknown fields are rejected, not ignored (`deny_unknown_fields` on every
  public struct): a typo must fail loudly.
- Limits are single-sourced: `MAX_PAGES` 200, `MAX_ITEMS_PER_PAGE` 500,
  `MAX_DOCUMENT_BYTES` 32 MiB. Changing one changes the schema, the SDK limits
  file and the tests together.
- Coordinates never travel as bare `f64`; `Length` is the only unit type, so a
  point-versus-millimetre mix-up is a compile error at the boundary.

## Verification

```sh
cargo test -p printkit-core --all-features
cargo run -p printkit -- schema --out /tmp/schema-check && diff -r /tmp/schema-check schema/
pnpm --dir packages/sdk-ts gen && pnpm --dir packages/sdk-ts test:types
```

Gate 5 covers schema drift; gate 5e fails when `limits.ts` or `types.ts` falls
behind the schema.

## Change log

- 2026-11-30: removed unused public helpers (`TextItem`/`Item::as_text`,
  `PageSpec::paper_name`, `Validated::into_document`). No behaviour change.
- 2026-11-25: page created from the crate's public surface. No code change.
