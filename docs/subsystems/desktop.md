# desktop

The Tauri console: a thin local UI over the loopback service. Optional for
users, required for anything that needs a window.

Owner paths: `apps/desktop`.

## Responsibilities

- Provide the business window (default 900×633, minimum 560×420) with Overview,
  Printers, Plugins and Settings always present, and Records, Logs and Jobs when
  their plugins are enabled.
- Start and stop the `printkit` sidecar, own the tray icon, and hide to tray on
  close instead of exiting.
- Bridge plugins into the UI through the declared UI slots and the plugin
  bridge, without letting a plugin page call arbitrary host functions.
- Ship both catalogues: every user-facing string comes from
  `packages/i18n/catalog`, never from a literal in a component.

## Boundaries

- It is a separate Cargo workspace and links no `printkit-*` crate. The only
  coupling is HTTP/WebSocket to `http://127.0.0.1`.
- It must not open the database, read trace files or write the registry on its
  own; those go through service endpoints so the service stays the single
  writer.
- No second instance: the app and `printkit serve` must not share a data
  directory and port.
- No developer window and no `--dev` flag in the shipped build.

## Source map

| Path | Behaviour |
|---|---|
| `apps/desktop/src-tauri/src/lifecycle.rs` | Sidecar start/stop, signal handling, tray interaction |
| `apps/desktop/src-tauri/src/commands.rs` | Commands exposed to the webview |
| `apps/desktop/src-tauri/src/control.rs` | Service discovery, pairing, session handling |
| `apps/desktop/src-tauri/src/layout.rs` | Window sizing and persisted layout |
| `apps/desktop/src-tauri/src/tray.rs` | Tray menu |
| `apps/desktop/src/App.vue` | Shell, routing between pages |
| `apps/desktop/src/views/` | Overview, Printers, Plugins, Records, Logs, Jobs |
| `apps/desktop/src/plugins/` | Plugin page bridge and availability checks |
| `apps/desktop/test/*.test.mjs` | Business, layout, plugin, records, PDF-print and polish tests |
| `apps/desktop/scripts/check-size.mjs` | Bundle size budget |

## Invariants

- Killing the shell stops its sidecar: `SIGTERM` and `SIGINT` both run the
  shutdown path. A terminated shell must not leave an orphan `printkit`
  process holding the port and lock.
- The first start seeds `plugins.toml` with `observability` and `records`
  enabled; an existing file is never overwritten, so a CLI data directory stays
  core-only.
- A missing or stopped service shows a banner and disables actions instead of
  failing silently; the page states what is unavailable and why.
- The window never grows below its minimum and remembers size/position across
  launches.

## Verification

```sh
pnpm --dir apps/desktop install --frozen-lockfile
pnpm --dir apps/desktop build
pnpm --dir apps/desktop test:desktop
pnpm --dir apps/desktop check:size
cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml
bash tests/scripts/desktop_smoke.sh
bash tests/scripts/desktop_control_live.sh
bash tests/scripts/desktop_orphan_probe.sh
```

The orphan probe is the regression test for sidecar cleanup; it is run by hand.
CI runs the opt-in sidecar probe under `PRINTKIT_GUI_E2E=true`, and the size
budget through `check:size` after every build. A GUI-dependent check is opt-in
and fails rather than skipping when enabled without a GUI session.

`apps/desktop/test/protocol-types.test.mjs` (part of `test:desktop`) compares
the shared view fields with `packages/sdk-ts/src/types.ts`; the desktop keeps
its own Tauri DTOs, but a rename on either side fails the test.

## Change log

- 2026-11-30: added the desktop/SDK field contract test; the view types stay
  local to the shell (ADR 0005).
- 2026-11-25: page created. The signal-driven sidecar shutdown and the
  first-start plugin seed recorded from `lifecycle.rs` and the contributing
  guide.
- 2026-11-30: CI now runs `check:size` after the build; the orphan probe stays a
  manual check because a hosted runner has no GUI session.
