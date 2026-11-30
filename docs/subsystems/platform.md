# platform

The only dyn boundary between orchestration and an operating system: render
HTML to PDF, submit PDF or raw bytes to a printer, open preview windows.

Owner paths: `crates/platform`, `crates/platform-mac`, `crates/platform-win`.

## Responsibilities

- Define the traits and value types both implementations share: `RenderHost`,
  `PrinterBackend`, `RenderSpec`, `PrintJob`, `HtmlPrintJob`, `RawJob`,
  `WindowId`, `PreviewRequest`, `SubmittedJob`, `PlatformError`.
- Provide `FakeRenderHost` and `FakePrinterBackend` under `test-support` so
  queue, timeout, crash and mock-print tests never open a real webview.
- macOS: `WKWebView.createPDF` on the main thread, `cupsPrintFile` submission,
  preview windows, and the snapshot/paint workarounds the headless CI runner
  forced.
- Windows: WebView2 `Print`/`PrintToPdfStream`, spooler enumeration and raw
  jobs, preview windows, and the single GDI raster path for dot-matrix devices.

## Boundaries

- Platform crates must not know `Document`, `Item` or `Page`. They receive a
  PDF or HTML plus parameters. The compiler cannot enforce this, so review and
  the public API do.
- `platform-mac` and `platform-win` never depend on each other, and each is
  compiled only for its own target. Gate 6 checks the edge, CI checks the
  targets.
- No cross-platform crate may depend on `engine`; the dependency arrow points
  the other way.
- No raster path exists yet. Gate 1 reserves the file `gdi.rs` under
  `crates/platform-win/src/` for a future dot-matrix GDI exception and fails
  any other raster symbol in the tree; the file is not implemented and a page
  must not imply it is.

## Source map

| Path | Behaviour |
|---|---|
| `crates/platform/src/lib.rs` | Traits, value types and the shared mm/pt/CSS-pixel conversions |
| `crates/platform/src/test_support.rs` | `FakeRenderHost` with crash/delay markers, `FakePrinterBackend` |
| `crates/platform-mac/src/host.rs` | `MacRenderHost`, `webview_info`, main-loop pumping |
| `crates/platform-mac/src/print.rs` | `MacPrinterBackend`, `SpoolerJob` |
| `crates/platform-mac/src/preview.rs` | Preview windows and page actions |
| `crates/platform-win/src/host.rs` | `WinRenderHost`, WebView2 runtime version gate |
| `crates/platform-win/src/print.rs` | `WinPrinterBackend`, spooler submission |
| `crates/platform-win/src/preview.rs` | Preview windows, `MAX_WINDOWS` |
| `crates/platform-win/src/sys.rs` | Process liveness, ACL restriction |

The dot-matrix GDI path is planned, not present: gate 1 reserves the file
`gdi.rs` under `crates/platform-win/src/` and rejects raster symbols anywhere
else.

## Invariants

- A render host is single-flight; the engine pool, not the host, provides
  concurrency.
- Windows capability reporting is honest: paper trays, job numbers and cancel
  are reported through `sys.info.capabilities`, never assumed. A missing
  capability becomes `E_UNSUPPORTED`, not a silent no-op.
- Preview windows are owned by the process that rendered them; `close_all`
  runs on shutdown so a killed service leaves no orphan window.
- Windows support is implemented but not verified on hardware. Any claim about
  Windows printing must keep that qualifier until a device run exists.
- Millimetre, point, CSS-pixel and inch conversions live in
  `crates/platform/src/lib.rs`; a backend does not repeat `25.4`, `72` or `96`.

## Verification

```sh
cargo test -p printkit-platform --all-features      # fake host, no webview
cargo test -p printkit-platform-win --lib           # pure unit tests, windows-latest
cargo test -p printkit-platform-mac                 # macOS only
bash tests/scripts/preview_e2e.sh                   # requires a GUI session
bash tests/scripts/fake_printer_mac.sh
```

CI cannot print: the Windows job runs unit tests only, and preview lives in an
opt-in job (`PRINTKIT_GUI_E2E=true`). A green CI run never claims real-device
printing works.

## Change log

- 2026-11-30: shared unit helpers replaced the per-backend literals; macOS is
  verified, Windows is type-checked and covered by its CI unit job.
- 2026-11-25: page created. Snapshot-based paint checks were removed from macOS
  capture because a compositor snapshot is not an oracle for the render tree
  `createPDF` paints; the current code validates content, not pixels.
