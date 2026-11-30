# pdf

The PDF object layer: assemble pages, validate embedded fonts and text maps,
append content streams and merge embedded PDFs as vector Form XObjects.

Owner paths: `crates/pdf`.

## Responsibilities

- Build a PDF from page content produced by the platform renderer, including
  blank page padding when a document declares more pages than the renderer
  returned.
- Preflight an embedded PDF before merge: encryption, page boxes, page count,
  damaged xref. Report a typed reason instead of handing malformed bytes to the
  renderer.
- Merge embedded PDF pages as Form XObjects with a content stream, keeping text
  and vectors vector. Never rasterise a page to place it.
- Validate the bundled font subset and repair a text map when the subset's
  ToUnicode data does not match its CID map.
- Concatenate finished PDFs for batch printing, with an optional document title.

## Boundaries

- Must not know about `Document`, printers, the service or the render pool.
  Input is bytes plus geometry; output is bytes.
- Must not be depended on by `render`, and must not depend on `engine`.
- No raster path. Gate 1 reserves the file `gdi.rs` under
  `crates/platform-win/src/` for a future dot-matrix GDI exception; that file
  does not exist yet, and any raster symbol anywhere else in the tree is a
  gate failure.

## Source map

| Path | Behaviour |
|---|---|
| `crates/pdf/src/lib.rs` | Internal `PdfDocument`, `assemble_embedded`, `assemble_embedded_with_title`, `blank_pages`, `is_pdf` |
| `crates/pdf/src/preflight.rs` | `EmbeddedPdf`, `EmbeddedProblem`: refuse before merge |
| `crates/pdf/src/merge.rs` | `PtRect`, `EmbeddedPage`, Form XObject construction and content stream |
| `crates/pdf/src/concat.rs` | `concat`, `concat_with_title`, `page_count` |

## Invariants

- Every merged embedded page is a Form XObject drawn by a content stream
  scaled to its target rectangle; no path in this crate calls an image encoder.
- `pages` in a result is the count read back from the produced PDF, not the
  JSON page count. Gate 9c asserts that difference.
- `parse_count` instrumentation exists only under the `parse-count` feature so
  a batch test can prove one PDF is not parsed twice; it must never be enabled
  by a release build.
- A preflight refusal maps to a stable error code (`E_PDF_ENCRYPTED`,
  `E_UNSUPPORTED`, `E_SCHEMA`) rather than a string.

## Verification

```sh
cargo test -p printkit-pdf --all-features
cargo bench -p printkit-pdf
bash scripts/gates.sh   # gates 9, 9b, 9c exercise real PDFs without a printer
bash tests/scripts/render_fidelity.sh
```

The merge benchmark is not a CI gate; it is run before a release and recorded
in `tests/baseline/perf.md`.

## Change log

- 2026-11-30: preflight, merge and concat share `is_pdf`, `is_encrypted` and
  `MAX_OBJECT_DEPTH`; no module keeps its own header, encryption or depth
  literal.
- 2026-11-30: narrowed the public surface: `PdfDocument`, `PDF_MAGIC` and
  `is_pdf` are crate-internal and the shallow `assemble` wrapper was deleted.
- 2026-11-25: page created. Preflight refusal codes and the no-raster rule
  recorded from the current implementation and gate 1.
