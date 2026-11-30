#!/usr/bin/env python3
"""Gate 18: design pages stay true to the tree.

Checks, in order:
  1. every page in docs/subsystems/ is listed in its README index;
  2. every page carries the six required sections;
  3. every repository path a page names inside backticks exists;
  4. every unit under crates/, plugins/, apps/ and packages/ is owned by a page.

A page that outlives the code it describes is the failure this gate exists for.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGES = ROOT / "docs" / "subsystems"
INDEX = PAGES / "README.md"
ROOTS = ("crates", "plugins", "apps", "packages", "scripts", "tests", "schema", "assets", "docs", ".github")
SECTIONS = (
    "## Responsibilities",
    "## Boundaries",
    "## Source map",
    "## Invariants",
    "## Verification",
    "## Change log",
)
PATH_TOKEN = re.compile(r"`([A-Za-z0-9_.\-/]+)`")


# A source file named relative to a page's owner path is a repository path too:
# `src/types.ts` under `packages/sdk-ts`, `service/error.rs` under
# `apps/printkit/src`. Directories (`exports/`) are not file references.
FILE_SUFFIXES = (".rs", ".ts", ".js", ".mjs", ".json", ".toml", ".css", ".vue", ".sh", ".py", ".md")
OWNER_PREFIXES = ("", "src/")

def fail(message: str) -> None:
    print(f"gate 18: {message}", file=sys.stderr)
    sys.exit(1)


def main() -> None:
    if not INDEX.is_file():
        fail("docs/subsystems/README.md is missing")

    pages = sorted(p for p in PAGES.glob("*.md") if p.name != "README.md")
    if not pages:
        fail("no design pages found")

    index_text = INDEX.read_text(encoding="utf-8")
    indexed = set(re.findall(r"\]\(([A-Za-z0-9_.\-]+\.md)\)", index_text))

    bodies: dict[str, str] = {}
    problems: list[str] = []

    for page in pages:
        text = page.read_text(encoding="utf-8")
        bodies[page.name] = text
        if page.name not in indexed:
            problems.append(f"{page.name} is not listed in docs/subsystems/README.md")
        for section in SECTIONS:
            if section not in text:
                problems.append(f"{page.name} is missing the section {section!r}")

    for name in sorted(indexed - {p.name for p in pages}):
        problems.append(f"README.md links {name}, which does not exist")

    covered: set[str] = set()
    for page in pages:
        owners = owner_paths(bodies[page.name])
        for token in set(PATH_TOKEN.findall(bodies[page.name])):
            # A bare file name (plugins.toml, gates.sh) is not a repository path.
            if "/" not in token:
                continue
            if token.startswith(ROOTS):
                token = token.rstrip("/")
                covered.add(token)
                if not (ROOT / token).exists():
                    problems.append(f"{page.name} points at a missing path: {token}")
                continue
            if token.endswith("/"):
                continue
            candidates = owner_candidates(token, owners)
            existing = next((path for path in candidates if (ROOT / path).exists()), None)
            if existing is not None:
                covered.add(existing)
            elif token.endswith(FILE_SUFFIXES):
                problems.append(
                    f"{page.name} points at a missing owner-relative path: {token}"
                )

    for group in ("crates", "plugins", "apps", "packages"):
        base = ROOT / group
        if not base.is_dir():
            continue
        for unit in sorted(p for p in base.iterdir() if p.is_dir()):
            rel = f"{group}/{unit.name}"
            if not is_covered(rel, covered):
                problems.append(f"{rel} has no design page (add it to the index and a page)")

    if problems:
        for problem in problems:
            print(f"gate 18: {problem}", file=sys.stderr)
        sys.exit(1)

    print(f"gate 18: ok ({len(pages)} design pages, all paths and units covered)")


def is_covered(rel: str, covered: set[str]) -> bool:
    """A unit is covered by its own path or a path inside it.

    Matching is on path boundaries, never as a substring: `crates/platform`
    must not be covered by `crates/platform-mac`, and `plugins/records` must
    not be covered by `plugins/records-v2`. A substring check passed the first
    night it existed and would have gone on passing for every future prefix
    sibling (nightly review, 2026-11-25).
    """
    if rel in covered:
        return True
    prefix = rel + "/"
    return any(token.startswith(prefix) for token in covered)


def owner_paths(text: str) -> list[str]:
    """Directories named on a page's `Owner paths:` line."""
    head = text.split("## Responsibilities", 1)[0]
    return [
        token.rstrip("/")
        for token in PATH_TOKEN.findall(head)
        if (ROOT / token.rstrip("/")).is_dir()
    ]


def owner_candidates(token: str, owners: list[str]) -> list[str]:
    """Repository paths a page-relative token may mean.

    A Rust crate or app keeps its sources under `src/`; a package keeps them at
    its root. Trying both is the whole rule, not a heuristic on the file name.
    """
    return [f"{owner}/{prefix}{token}" for owner in owners for prefix in OWNER_PREFIXES]


def selftest() -> None:
    cases = [
        ("crates/platform", {"crates/platform"}, True),
        ("crates/platform", {"crates/platform/src/lib.rs"}, True),
        ("crates/platform", {"crates/platform-mac"}, False),
        ("plugins/records", {"plugins/records-v2"}, False),
        ("crates/core", {"crates/core-tls/src/lib.rs"}, False),
    ]
    candidates = owner_candidates("service/error.rs", ["apps/printkit"])
    if candidates != [
        "apps/printkit/service/error.rs",
        "apps/printkit/src/service/error.rs",
    ]:
        print(f"gate 18 selftest failed: owner candidates {candidates}", file=sys.stderr)
        sys.exit(1)
    for rel, covered, expected in cases:
        actual = is_covered(rel, covered)
        if actual != expected:
            print(f"gate 18 selftest failed: {rel} in {sorted(covered)} -> {actual}", file=sys.stderr)
            sys.exit(1)
    print("gate 18 selftest: ok (boundary matching and owner paths, 7 cases)")


if __name__ == "__main__":
    if "--selftest" in sys.argv:
        selftest()
    else:
        main()
