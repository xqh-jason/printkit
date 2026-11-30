# render

A validated document becomes one self-contained HTML string. Pure text in,
pure text out: no browser, no printer, no filesystem.

Owner paths: `crates/render`, `crates/barcode`.

## Responsibilities

- Lay out pages, frames and items into a single HTML document with print CSS
  (`@page`, page breaks, table headers repeated per page).
- Sanitize caller HTML and SVG so no script, event handler or remote resource
  survives into the rendered page.
- Compute row heights for table pagination (`RowHeights`), so a table can be
  split across pages without cutting a row.
- Draw vector shapes and barcodes as inline SVG.
- Warn instead of failing when a glyph is missing from the bundled font subset.

## Boundaries

- Must not depend on `crates/platform*`. Render produces HTML; it does not know
  a printer exists. Gate 6 asserts the dependency edge.
- Must not produce a PDF or write a file. `crates/pdf` and `crates/engine` own
  that.
- No network access. URL bodies arrive already fetched (see `engine.md`); the
  renderer only inlines what it was given.
- No barcode encoding algorithms in `crates/barcode`: `rxing` encodes, this
  crate validates parameters (EAN-13 check digit, Code 128 character set) and
  emits SVG.

## Source map

| Path | Behaviour |
|---|---|
| `crates/render/src/html.rs` | `render_document_with_heights` (public), page/frame/item emission, print CSS |
| `crates/render/src/table.rs` | Table layout, column widths, row splitting |
| `crates/render/src/sanitize.rs` | HTML and SVG allow-lists, attribute and URL filtering |
| `crates/render/src/fonts.rs` | Font stack, subset reference, `RenderWarning` for missing glyphs |
| `crates/render/src/shape.rs` | Shape geometry to SVG |
| `crates/barcode/src/lib.rs` | Symbology checks, quiet zone, `to_svg` |

## Invariants

- Output is a single HTML string with no external subresource: images are data
  URIs, fonts are referenced through the bundled subset, SVG is inline. A page
  that renders offline in CI must render offline on a user's machine.
- Caller-controlled markup passes the sanitizer; the sanitizer is deny-by-
  default, not a blocklist of known-bad tags.
- Escaping is applied to text content and attribute values by construction, so
  a document field cannot break out of its element.
- Table pagination never splits a row, and a header repeats on every page that
  carries part of the table.

## Verification

```sh
cargo test -p printkit-render -p printkit-barcode
cargo test -p printkit-engine --all-features
bash scripts/gates.sh   # gate 14: geometry, table pagination, render fidelity
```

Gate 14 compares rendered output against baselines with `pdftotext` and
poppler; a missing poppler is a failure, not a skip. `tests/scripts/table_fit.sh`
covers the multi-page table case end to end.

## Change log

- 2026-11-30: `to_html`, `render_document` and `render_document_with` became
  test-only helpers; the engine and bench call
  `render_document_with_heights` directly.
- 2026-11-25: page created. Records the SVG-background decision: page
  backgrounds declared as SVG are emitted as inline vector markup, because
  WebKit's `createPDF` exported a data-URI `<img>` blank on a headless runner.
