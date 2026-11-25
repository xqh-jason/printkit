## What changed

Describe the capability and the user-visible result.

## Why

Link the issue or explain the problem this solves.

## Verification

State the machine, what ran, and what did not. A green claim without numbers is
not verification.

- Machine and OS (for example `macos-15 arm64`).
- Commands run and the pass counts (`497 passed`, `gates 0-18, 0 skips`).
- Failures that already existed on the base commit, by name.
- What was **not** run (hardware, GUI, another OS) and why.

Paste the commands you ran. For document or protocol changes, include the
regenerated schema check.

```sh
cargo +nightly fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
bash scripts/gates.sh
```

## Checklist

- [ ] Every commit is English and carries no step or milestone identifier.
- [ ] New dependencies are permissively licensed and pass `cargo deny check`.
- [ ] Generated `schema/` is up to date.
- [ ] No company names, internal hostnames, credentials or real customer data.
- [ ] Public contract or capability changes are reflected in the documentation.
- [ ] The affected `docs/subsystems/` page is updated in this branch (gate 18).
- [ ] A recurring failure has an entry in `docs/LESSONS.md`; a third occurrence
      is promoted into `docs/code-standards.md`.
