# ADR 0003 — public surface is what the product uses

- Status: accepted, 2026-11-30
- Scope: `crates/core`, `crates/pdf`, `crates/render`, `crates/schema`, `crates/barcode`

## Context

None of the `printkit-*` crates are published; the binary is the product. The
audit found public items with no caller outside their own tests: `TextItem` and
`Item::as_text`, `PageSpec::paper_name`, `Validated::into_document`,
`pdf::assemble`, the public `PdfDocument`, `schema::write_repository`, and
`render::to_html`/`render_document`/`render_document_with`. The same audit found
shallow wrappers that only forwarded to another function.

## Decision

- A public item exists because another crate, another target or a published
  contract uses it. "A consumer might want it" is not evidence.
- A helper used only by the crate's own tests is `#[cfg(test)]`; a helper used
  only inside the crate is `pub(crate)`.
- A wrapper that adds no invariant is deleted, not kept for symmetry.
- Published contracts (`schema/`, protocol types, SDK bindings) keep their
  surface: those are versioned and drift-checked.

## Alternatives rejected

- Keep the items and document them: rustdoc for an unpublished crate is not a
  contract, and dead surface makes every future rename look larger.
- Keep `to_html` because a bench used it: the bench should measure the
  production path (`render_document_with_heights`), not a test convenience.

## Consequences

- Rustdoc and `-D missing_docs` cover a smaller, used surface.
- Deleting a variant or helper is a pre-1.0 change; after the first public
  release, `CHANGELOG.md` and the versioning rule apply to the published
  contracts, not to internal crates.
- A future external consumer must add its use deliberately; the compiler no
  longer hints at dead API.
