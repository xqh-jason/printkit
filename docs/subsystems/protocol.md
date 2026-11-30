# protocol

The published wire contract: envelopes, the frozen method table, error and
warning codes, scopes and capabilities.

Owner paths: `crates/protocol`.

## Responsibilities

- Define the WebSocket envelope (`Hello`, `Welcome`, `Rejected`, `Request`,
  `Response`) and job events, with `PROTOCOL_VERSION = 1`.
- Hold the frozen 22-descriptor table (the `hello` handshake plus 21 request
  methods) with each method's params schema, result schema and required scope.
- Own the error and warning code enums used by every layer, so a code cannot be
  invented at a call site.
- Generate `schema/protocol-v1.json` and the SDK's TypeScript types and method
  signatures.
- Describe observability views (trace events, records, statistics) as wire
  types, separate from the storage types in `store`.

## Boundaries

- No IO and no business logic: types, codes and the method table only.
- No dependency on `engine`, `store`, `trace` or any platform crate. The
  service maps its internal state into these types.
- Never change an existing method's semantics inside protocol version 1 after
  the first public release; add a method or bump the version instead.

## Source map

| Path | Behaviour |
|---|---|
| `crates/protocol/src/envelope.rs` | Handshake, request/response envelopes, scopes, capabilities, job state |
| `crates/protocol/src/methods.rs` | `METHODS`: 22 descriptors plus params/results |
| `crates/protocol/src/code.rs` | `ErrorCode`, `WarningCode`, and `from_wire` parsing |
| `crates/protocol/src/types.rs` | Platform, printer, paper, job status and error views |
| `crates/protocol/src/observability.rs` | Trace, records and statistics wire types |
| `crates/protocol/tests/typescript.rs` | Generated-binding drift test |

## Invariants

- The method table is data, not code: `protocol-v1.json` and the generated SDK
  signatures both come from it. Adding a method without regenerating fails the
  protocol test and the SDK type test.
- Every method declares a scope; an admin-only method cannot be reached with a
  print token.
- Unknown fields are rejected at the envelope, so a client typo is an error
  rather than a silently ignored parameter.
- A code a server emits exists in `ErrorCode::ALL`; `E_CONFIG` is part of the
  table because the plugin admin API reports a broken registry file. Servers
  parse client strings through `ErrorCode::from_wire`, never through a local
  table.
- `hello` carries enough for the server to reject a foreign origin before any
  document is accepted; gate 9d feeds the real handshake through the published
  schema.

## Verification

```sh
cargo test -p printkit-protocol --all-features
cargo run -p printkit -- schema --out /tmp/schema-check && diff -r /tmp/schema-check schema/
pnpm --dir packages/sdk-ts gen && pnpm --dir packages/sdk-ts test:types
bash tests/scripts/ws_handshake_limits.sh
```

## Change log

- 2026-11-30: added `E_CONFIG` and `ErrorCode::from_wire`; the plugin API had
  emitted `E_CONFIG` while the enum could not represent it.
- 2026-11-30: corrected the method count to 22 descriptors (21 request methods
  plus `hello`); the page still said 17.
- 2026-11-25: page created. Method count and version (1) read from the
  current table.
