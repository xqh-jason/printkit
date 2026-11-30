# ADR 0001 — one HTTP error envelope, typed codes

- Status: accepted, 2026-11-30
- Scope: `apps/printkit/src/service`, `crates/protocol`

## Context

Nine modules built the same JSON failure object with small differences:
`admin`, `exports`, `observability`, `plugins`, `print_batch`, `records`,
`ws`, the JSON catcher and the CLI. Three status→code tables had different
fallbacks, and `admin` sometimes omitted `ok` entirely. `PluginError` returned
`E_CONFIG`, a code absent from `ErrorCode::ALL`, so a server could emit a code
no typed client could parse. The batch and WebSocket paths parsed error strings
through their own linear searches.

## Decision

- `apps/printkit/src/service/error.rs` owns the HTTP envelope, the status→code
  table and the code→status fallback. `detail` is omitted, not `null`, unless a
  handler has structured data.
- `crates/protocol/src/code.rs` owns the vocabulary. `E_CONFIG` is a variant
  because the plugin API already emits it. `ErrorCode::from_wire` is the only
  parser; a server falls back to `E_JOB_FAILED`, never to a code this build
  cannot represent.
- Domain status choices stay in their domain (`409` for a plugin conflict,
  `404` for a disabled plugin route); only the shared fallback is central.
- Gate 19 rejects a hand-built `{"ok": false, …}` envelope outside
  `service/error.rs`.

## Alternatives rejected

- Put the status map in `crates/protocol`: protocol is wire data with no HTTP
  dependency, and the SDK does not need Salvo's status enum.
- Keep a local `fail` helper per module: that is exactly the drift being
  removed; a forwarding helper still lets each module change shape.
- Map unknown codes to `E_CONNECT`: a server-side unknown code is a job
  failure, not a transport failure.

## Consequences

- Adding a failure code means adding a variant, regenerating schema/SDK, and
  deciding its status; a string literal at a call site no longer compiles.
- The wire shape is stable (`ok`, `error.code`, `error.message`, optional
  `error.detail`); admin endpoints that previously omitted `ok` now carry it,
  which is additive for clients that branch on `error.code`.
- The batch route now uses the same status table as other routes, so an
  `E_NOT_FOUND` rejection is `404` rather than `500`.
