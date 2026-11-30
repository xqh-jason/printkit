# packages

The two pnpm packages that are not Rust: the TypeScript SDK and the shared
i18n catalogue.

Owner paths: `packages/sdk-ts`, `packages/i18n`.

## Responsibilities

- `@printkit/sdk`: a thin client over the protocol. Connection, discovery of a
  running service, heartbeat and reconnect, encoding of document payloads,
  error mapping, and one method per protocol entry.
- Generated files only where the contract is Rust-owned: `src/types.ts`,
  `src/methods.ts` and `src/limits.ts` come from `crates/protocol` and
  `crates/core`. Hand-written files are `client.ts`, `connection.ts`,
  `discovery.ts`, `encoding.ts`, `errors.ts`, `index.ts` and `mapping.ts`.
- `@printkit/i18n`: the `en` and `zh-CN` catalogues, the lookup core and the Vue
  adapter used by the desktop app.
- Ship a browser bundle that a plain HTML page can vendor, so a web page can
  talk to the service without a build step.

## Boundaries

- Neither package is a Cargo workspace member. No Rust crate may depend on
  them, and they must not depend on `printkit-*` code except through generated
  types (gate 6 and the sdk-ts Cargo grep keep it that way).
- No business logic in the SDK: it encodes, sends and maps. Rendering, queueing
  and validation are server-side and must not be reimplemented in TypeScript.
- No literal user-facing string in the desktop app while a catalogue key
  exists; gate 5d fails on a missing key or a mismatched placeholder.

## Source map

| Path | Behaviour |
|---|---|
| `packages/sdk-ts/src/client.ts` | The public client surface |
| `packages/sdk-ts/src/connection.ts` | WebSocket lifecycle, reconnect, pending requests |
| `packages/sdk-ts/src/discovery.ts` | Finding a loopback service |
| `packages/sdk-ts/src/encoding.ts` | Document and payload encoding |
| `packages/sdk-ts/src/errors.ts` | Error-code mapping |
| `packages/sdk-ts/src/index.ts` | Package entry point |
| `packages/sdk-ts/scripts/gen-methods.mjs` | Generator for methods and types |
| `packages/sdk-ts/scripts/verify.mjs` | Drift check between generated files and source |
| `packages/sdk-ts/scripts/check-browser.mjs` | Browser-bundle smoke check |
| `packages/i18n/catalog/en.json`, `zh-CN.json` | The only user-facing strings |
| `packages/i18n/src/core.js` | Lookup, fallback, placeholder formatting |
| `packages/i18n/test/check.mjs` | Key and placeholder parity, plus usage scan |

## Invariants

- Generated files are never edited by hand. `pnpm --dir packages/sdk-ts gen`
  followed by a clean diff is the test; the protocol test and `verify.mjs`
  catch the reverse direction.
- A method's TypeScript signature is derived from the protocol table, so an
  SDK call cannot address a method the service does not implement.
- Reconnect never re-sends a request whose outcome is unknown; the caller sees
  a typed failure and decides. Silent retries would double-print.
- Both catalogues carry identical keys and placeholders, and a key referenced
  in `apps/desktop/src` must exist in both.

## Verification

```sh
pnpm --dir packages/sdk-ts check:generated
pnpm --dir packages/sdk-ts check:types
pnpm --dir packages/sdk-ts test
pnpm --dir packages/sdk-ts test:browser
pnpm --dir packages/sdk-ts test:types
node packages/i18n/test/check.mjs
pnpm --dir packages/i18n test
```

CI runs the SDK job and gate 5d separately, so a broken catalogue cannot hide
behind a green Rust build. Gate 5e checks `types.ts`/`limits.ts` without
rewriting them and runs `gen-methods --check` for the method table.

## Change log

- 2026-11-30: gate 5e and the SDK `check:generated` step enforce the generated
  bindings without a mutating `gen` first.
- 2026-11-25: page created. Generated-versus-hand-written file split recorded
  from the contributing guide and the generator scripts.
