# Lessons

What broke, why, and what now prevents it. Newest first.

Rules: one entry per incident or per pattern. Each entry states the rule, the
why, and the evidence (commit, gate, or file). `Seen: N` counts independent
occurrences — the same mistake found again in another subsystem increments it.

There are two promotion paths, and the `Promoted:` line says which one applied:

- **A new class of mistake** waits for the third independent occurrence, then
  becomes a rule in `docs/code-standards.md`, and the entry gets
  `Promoted: <rule>`. Entries still at `Seen: 1` or `2` without a `Promoted:`
  line are not promoted yet.
- **A variant of a rule that already exists** is promoted immediately, by
  extending that rule and its evidence, so a `Seen: 1` entry can already carry
  `Promoted:`. Extending a rule is preferred over minting a new rule number.
- **Early promotion** is allowed when the incident shows that waiting would keep
  a harmful behaviour in place (a check that returns the wrong error, not one
  that merely misses a case). The entry then says `Promoted (early):` and why.

This file is not a changelog. A commit that is merely interesting stays in git;
only a lesson that should change future behaviour belongs here.

---

## 2026-11-30 — A path bom-ref is unique per build host

**Rule:** when merging SBOM shards, take registry components only. A workspace
member's `path+file:` bom-ref contains the builder's absolute path, so the same
crate looks new on every host and duplicates the first-party list.

**Why:** the Windows shard merge added every component, and
`unique_by(."bom-ref")` kept both the macOS and Windows copies of all 16
workspace crates. The regenerated notices jumped from 19 to 35 first-party
entries and release verification failed with “THIRD-PARTY-NOTICES.md is stale”.

**Evidence:** Release run `46368724531`, publish step “Assemble and verify the
bundle”; fix in `scripts/release.sh`.

**Seen:** 1. **Promoted:** no rule yet; assembling with Windows shards fails
closed on the stale notices.

---

## 2026-11-30 — Git Bash's `link.exe` is not the linker

**Rule:** a Windows build launched through bash must put the MSVC toolchain
directory (the one owning `cl.exe`) ahead of `PATH`, then verify `link.exe` is
not Git's `/usr/bin/link`.

**Why:** `release.sh` runs under Git Bash on `windows-latest`, where
`/usr/bin/link.exe` is GNU `link`. rustc's build scripts failed with “extra
operand” instead of linking. The CI `windows` job missed it because its cargo
steps run under PowerShell, not bash.

**Evidence:** Release run `46358833900`, job `build-windows`, step `Build
desktop shard`; fix in `scripts/release.sh` (`prepend_msvc_toolchain`).

**Seen:** 1. **Promoted:** no rule yet; the guard fails closed.

---

## 2026-11-30 — A migrating database is not a configured database

**Rule:** a read before the single-instance lock must tolerate the database the
lock winner is still migrating. Treat `user_version = 0` as “no DB settings”.

**Why:** `serve` loaded configuration, including DB settings, before acquiring
the lock. On a fresh data directory the lock loser could query `setting` while
the winner was still in V1 and exit with `E_CONFIG` (“no such table: setting”)
instead of `E_ALREADY_RUNNING`, the only refusal the lock-race check accepts.

**Evidence:** Release run `46355576918`, gate 15 (`lock_race`) round 5; fix in
`Store::read_settings` plus the unmigrated-database unit test.

**Seen:** 1. **Promoted:** no rule yet; gate 15 and the store unit test.

---

## 2026-11-30 — A stale real binary fails as “no printer”

**Rule:** a fake-render acceptance script must run the fake-render binary it
built, not an ambient `target/debug/printkit`. The release verify job builds the
real sidecar into that path before the trace check runs.

**Why:** `trace_subscribe.sh` defaulted to `target/debug/printkit` and built a
fake-render binary only when that path was absent. `prepare-sidecar.sh debug`
had already put a real binary there, so the trace check started the real
service on a runner with no default printer and failed with
`E_PRINTER_NOT_FOUND` after 27 minutes of verify steps. The CI e2e job missed
it because it has no prior root build.

**Evidence:** Release run `46352381753`, step `trace subscribe`; fix in
`tests/scripts/trace_subscribe.sh`, which now reuses the `mock_print.sh` fake
target.

**Seen:** 1. **Promoted:** no rule yet; the script builds into
`target/fake-render`.

---

## 2026-11-25 — A substring is not a path match

**Rule:** when a check compares repository paths, match path boundaries; a
substring hit is not coverage.

**Why:** gate 18's first version asked `rel in page_text`. `crates/platform` was
therefore satisfied by the string `crates/platform-mac`, and every future
prefix sibling (`crates/core-tls`, `plugins/records-v2`) would have passed
silently while owning no page. The gate was green, the rule was not enforced.

**Evidence:** found by the first nightly review run (job `3de8379045e7`,
`_work/review/nightly-2026-11-25.md`); fixed in `scripts/check-design-pages.py`
with `is_covered` plus a five-case `--selftest`, and the negative case was
proven by creating an empty `crates/zzz-probe` (gate failed) and removing it
(gate passed).

**Seen:** 1. **Promoted:** C10 (extended to boundary matching).

---

## 2026-11-24 — A plausible fix can be the wrong oracle

**Rule:** do not gate PDF content on a screenshot, a snapshot or any signal from
the display compositor. Gate on the artefact you ship.

**Why:** `createPDF` paints the render tree, not the on-screen compositor. A
snapshot can be non-white while the PDF is blank, and the reverse. A pixel check
added one day was removed the next because it retried a white snapshot until the
render budget expired and reported `E_TIMEOUT` instead of the real state.

**Evidence:** `4107bb1` added corner sampling of a `WKWebView` snapshot;
`7d32048` removed the guard and fixed the actual cause (SVG page background
emitted as a data-URI `<img>`, which WebKit exported blank) by writing inline
vector markup.

**Seen:** 2 (the original white-page report, then the guard's own false
`E_TIMEOUT`). **Promoted (early):** C23 — the guard did not merely miss a case,
it produced a wrong error, so a third occurrence was not worth waiting for.

---

## 2026-11-24 — Headless macOS reverse DNS stalls a fixture server

**Rule:** a test fixture server must not depend on `socket.getfqdn()`.

**Why:** CPython's `http.server` resolves its own hostname between `bind()` and
`listen()`. On macOS 15+ local-network privacy can stall that lookup for about
35 seconds, so the socket is bound but not listening and the readiness probe
sees `ECONNREFUSED`. The Intel runner failed a gate that had nothing to do with
the change.

**Evidence:** commit `68af28b`; the replacement is
`tests/scripts/http_fixture_server.py`, which patches the lookup before starting
the server and prints the server's own output when it fails.

**Seen:** 1. **Promoted:** no gate yet; the script is the fix.

---

## 2026-11-24 — A shell gate can pass by being a no-op

**Rule:** never write `! grep` under `set -e`; collect output, then test it.
Check both directions of a whitelist rule. Do not pipe `cargo tree` into
`grep -q` under `pipefail`.

**Why:** three distinct ways the gate script reported success without checking:
`set -e` exempts an inverted command status (gate is a no-op), two chained
`grep -v` filters are OR rather than AND (the one allowed exception goes
unchecked), and `grep -q` closing the pipe makes the upstream exit 141 while
`pipefail` hides the match. Each was reproduced before it was fixed.

**Evidence:** architecture page rev 9 and rev 10; the current gate 1 is two
checks, gate 6 uses `tree_has` over a herestring.

**Seen:** 3 (gate 1 no-op, `cargo metadata` no-op, gate 6 SIGPIPE — plus the
AND/OR case). **Promoted:** C7, C8, C9, C10.

---

## 2026-11-23 — A timing assertion is not a synchronisation point

**Rule:** never assert a race outcome by assuming the other side already ran.

**Why:** the hook-drop test measured `drop()` and assumed the worker had
dequeued the hook. On a loaded runner the timeout expired before dequeue, so a
correct implementation looked broken. The fixed test proves the join instead of
timing it.

**Evidence:** commit `9ea2c78` ("test: prove hook drop joins a started worker").

**Seen:** 1. **Promoted:** C6.

---

## 2026-11-23 — Quitting the window is not the only exit

**Rule:** every long-lived process must die on `SIGTERM` and `SIGINT`, not just
on the UI event that usually ends it.

**Why:** Tauri's `ExitRequested` fires for UI quits only. A direct termination
signal killed the shell while the sidecar kept the port, the data directory and
the single-instance lock. The next start then failed with `E_ALREADY_RUNNING`
for a service nobody could see.

**Evidence:** commit `9ea2c78` ("fix(desktop): stop the sidecar on SIGTERM and
SIGINT"); regression probe `tests/scripts/desktop_orphan_probe.sh`.

**Seen:** 1. **Promoted:** no rule yet; `tests/scripts/desktop_orphan_probe.sh`
and `tests/scripts/signal_shutdown.sh` are the checks.

---

## 2026-11-23 — CI green is not device green

**Rule:** describe Windows printing as implemented and unverified until a
hardware run exists, and keep that qualifier in the crate description, the CI
comment and the CLI page.

**Why:** the Windows job compiles `platform-win` and runs pure unit tests; it
has no WebView2 runtime and no printer. A green check is a compile and logic
claim, nothing more. Losing the qualifier turns a build result into a support
promise.

**Evidence:** `windows` job in `.github/workflows/ci.yml`;
`crates/platform-win/Cargo.toml` description.

**Seen:** 1. **Promoted:** C3.
